//! One writer per state directory. Nginx terminates TLS, limits the body and supplies X-Real-IP.
#[allow(dead_code)]
#[path = "../../src/book.rs"]
mod book;
use argon2::{
    password_hash::SaltString, Algorithm, Argon2, Params, PasswordHash, PasswordHasher,
    PasswordVerifier, Version,
};
use rand_core::{OsRng, RngCore};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    fs,
    io::Write,
    time::{Instant, SystemTime, UNIX_EPOCH},
};
use tiny_http::{Header, Request, Response, Server};
use uuid::Uuid;

type Error = (u16, &'static str);
const BAD: Error = (400, "请求格式有误");
const AUTH: Error = (401, "登录已过期，请重新登录");
const IO: Error = (500, "存档服务暂时不可用");
const INVALID: Error = (10002, "账号或密码有误");
const CONFLICT: Error = (10003, "异地进度已更新，本机副本已保留");
const LIMIT: Error = (429, "操作过于频繁，请稍后重试");

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
}
fn password() -> Argon2<'static> {
    Argon2::new(
        Algorithm::Argon2id,
        Version::V0x13,
        Params::new(32768, 3, 1, None).unwrap(),
    )
}
fn digest(s: &str) -> String {
    format!("{:x}", Sha256::digest(s.as_bytes()))
}
fn read(name: &str) -> Result<Value, Error> {
    let bytes = fs::read(format!("{name}.json")).map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            INVALID
        } else {
            IO
        }
    })?;
    serde_json::from_slice(&bytes).map_err(|_| IO)
}
fn store(name: &str, doc: &Value) -> Result<(), Error> {
    let mut file = fs::File::create("pending").map_err(|_| IO)?;
    file.write_all(doc.to_string().as_bytes())
        .and_then(|_| file.sync_all())
        .and_then(|_| fs::rename("pending", format!("{name}.json")))
        .and_then(|_| fs::File::open(".")?.sync_all())
        .map_err(|_| IO)
}
fn field<'a>(obj: &'a Value, key: &str) -> Result<&'a str, Error> {
    obj[key].as_str().ok_or(BAD)
}
fn progress(o: &Value) -> Result<book::Save, Error> {
    book::Save::parse(field(o, "progress")?).ok_or((10004, "进度校验失败"))
}
fn header<'a>(r: &'a Request, key: &'static str) -> Option<&'a str> {
    r.headers()
        .iter()
        .find(|h| h.field.equiv(key))
        .map(|h| h.value.as_str())
}
#[derive(Default)]
struct Service {
    sessions: HashMap<String, (String, u64)>,
    seen: HashMap<Uuid, u64>,
    counts: HashMap<String, (u64, u16)>,
    sweep: u64,
}
impl Service {
    fn limit(&mut self, key: String, limit: u16, sec: u64) -> Result<(), Error> {
        let count = self.counts.entry(key).or_default();
        if count.0 < now() {
            *count = (now() + sec, 0)
        }
        if count.1 >= limit {
            return Err(LIMIT);
        }
        count.1 += 1;
        Ok(())
    }
    fn request(
        &mut self,
        r: &mut Request,
        path: &str,
        id: &mut Option<Uuid>,
    ) -> Result<Value, Error> {
        let ts = now();
        if self.sweep < ts {
            self.sessions.retain(|_, s| s.1 > ts);
            self.seen.retain(|_, s| *s > ts);
            self.counts.retain(|_, s| s.0 > ts);
            self.sweep = ts + 60;
        }
        if (r.method().as_str(), path) == ("GET", "health") {
            return Ok(json!({"version":2}));
        }
        if !matches!(
            (r.method().as_str(), path),
            ("POST", "users" | "sessions" | "sessions/logout") | ("PUT", "progress")
        ) {
            return Err((404, "接口不存在"));
        }
        if header(r, "Content-Type").and_then(|s| s.split(';').next()) != Some("application/json")
            || r.body_length().unwrap_or(8193) > 8192
        {
            return Err(BAD);
        }
        let mut bytes = Vec::new();
        r.as_reader().read_to_end(&mut bytes).map_err(|_| BAD)?;
        let root: Value = serde_json::from_slice(&bytes).map_err(|_| BAD)?;
        let uid = Uuid::parse_str(field(&root, "requestId")?).map_err(|_| BAD)?;
        *id = Some(uid);
        if uid.get_version_num() != 4
            || ts.abs_diff(root["timestamp"].as_u64().ok_or(BAD)? / 1000) > 300
        {
            return Err((400, "请检查系统时间"));
        }
        if self.seen.insert(uid, ts + 610).is_some() {
            return Err((409, "重复请求"));
        }
        let o = &root["request"];
        if !o.is_object() {
            return Err(BAD);
        }
        let ip = header(r, "X-Real-IP").unwrap_or("local");
        if matches!(path, "users" | "sessions") {
            self.limit(format!("ip:{ip}"), 18, 60)?;
            let name = field(o, "username")?.to_ascii_lowercase();
            let pass = field(o, "password")?;
            if !(2..=20).contains(&name.len())
                || !name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
                || !(8..=128).contains(&pass.chars().count())
            {
                return Err(BAD);
            }
            self.limit(format!("user:{name}"), 10, 60)?;
            let doc = if path == "users" {
                self.limit(format!("new:{ip}"), 6, 3600)?;
                match read(&name) {
                    Ok(_) => return Err((10001, "该账号已被注册")),
                    Err(INVALID) => {}
                    Err(e) => return Err(e),
                }
                let save = progress(o)?;
                let hash = password()
                    .hash_password(pass.as_bytes(), &SaltString::generate(&mut OsRng))
                    .map_err(|_| IO)?
                    .to_string();
                let doc = json!({"hash":hash,"progress":save.encode(),"version":1});
                store(&name, &doc)?;
                doc
            } else {
                let doc = read(&name)?;
                let hash = PasswordHash::new(field(&doc, "hash")?).map_err(|_| IO)?;
                password()
                    .verify_password(pass.as_bytes(), &hash)
                    .map_err(|_| INVALID)?;
                doc
            };
            let mut random = [0u8; 32];
            OsRng.fill_bytes(&mut random);
            let token = format!("{:x}", Sha256::digest(random));
            self.sessions
                .insert(digest(&token), (name.clone(), ts + 86400));
            Ok(
                json!({"username":name,"token":token,"progress":doc["progress"],"version":doc["version"]}),
            )
        } else {
            let key = digest(
                header(r, "Authorization")
                    .and_then(|s| s.strip_prefix("Bearer "))
                    .ok_or(AUTH)?,
            );
            if path == "sessions/logout" {
                self.sessions.remove(&key);
                return Ok(json!({}));
            }
            let (name, expires) = self.sessions.get(&key).ok_or(AUTH)?;
            if *expires <= ts {
                return Err(AUTH);
            }
            let mut doc = read(name)?;
            let ver = doc["version"].as_u64().ok_or(IO)?;
            if o["version"].as_u64() != Some(ver) {
                return Err(CONFLICT);
            }
            let save = progress(o)?;
            if save.done < progress(&doc)?.done {
                return Err(CONFLICT);
            }
            doc["progress"] = json!(save.encode());
            doc["version"] = json!(ver + 1);
            store(name, &doc)?;
            Ok(json!({"version":ver+1}))
        }
    }
}
fn main() {
    let port = std::env::var("ASHBELL_PORT")
        .unwrap_or_else(|_| "18647".into())
        .parse::<u16>()
        .unwrap();
    let server = Server::http(("127.0.0.1", port)).unwrap();
    let mut api = Service::default();
    for mut req in server.incoming_requests() {
        let start = Instant::now();
        let path = match req.url().strip_prefix("/ashbell/api/v1/") {
            Some(p @ ("health" | "sessions" | "users" | "progress" | "sessions/logout")) => {
                p.to_owned()
            }
            _ => "unknown".to_owned(),
        };
        let mut id = None;
        let (code, msg, data) = match api.request(&mut req, &path, &mut id) {
            Ok(v) => (200, "成功", v),
            Err((c, m)) => (c, m, Value::Null),
        };
        eprintln!(
            "requestId={} uri=/ashbell/api/v1/{path} elapsedMs={} code={code}",
            id.unwrap_or_default(),
            start.elapsed().as_millis()
        );
        let result = json!({"code":code,"msg":msg,"data":data});
        let _ = req.respond(
            Response::from_string(result.to_string())
                .with_status_code(if code < 600 { code } else { 200 })
                .with_header(
                    Header::from_bytes("Content-Type", "application/json; charset=utf-8").unwrap(),
                )
                .with_header(Header::from_bytes("Cache-Control", "no-store").unwrap()),
        );
    }
}
