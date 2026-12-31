use crate::ui::GOLD;
use crate::{book::Save, ui::*};
use macroquad::prelude::*;
use serde_json::{json, Value};
use std::{
    fs,
    path::PathBuf,
    sync::mpsc::{self, Receiver},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use uuid::Uuid;
#[cfg(not(test))]
const BASE: &str = "https://150.158.83.85/ashbell/api/v1";
#[cfg(test)]
const BASE: &str = "http://127.0.0.1:18649/ashbell/api/v1";
type Reply = Result<Value, u64>;
fn call(route: &str, body: Value, token: &str) -> Reply {
    let agent = ureq::AgentBuilder::new()
        .redirects(0)
        .timeout(Duration::from_secs(9))
        .build();
    let mut req = agent.request(
        if route == "progress" { "PUT" } else { "POST" },
        &format!("{BASE}/{route}"),
    );
    if !token.is_empty() {
        req = req.set("Authorization", &format!("Bearer {token}"))
    }
    let payload = json!({"requestId":Uuid::new_v4().to_string(),"timestamp":SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis(),"request":body});
    let res = match req.send_json(payload) {
        Ok(r) | Err(ureq::Error::Status(_, r)) => r,
        Err(_) => return Err(0),
    };
    let mut v: Value = res.into_json().map_err(|_| 0u64)?;
    match v["code"].as_u64() {
        Some(200) => Ok(v["data"].take()),
        c => Err(c.unwrap_or_default()),
    }
}
fn send(route: &'static str, body: Value, token: String) -> Receiver<Reply> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(call(route, body, &token));
    });
    rx
}
#[derive(Default)]
pub struct Cloud {
    pub name: String,
    pass: String,
    password: bool,
    create: bool,
    token: String,
    version: u64,
    job: Option<Receiver<Reply>>,
    saving: Option<Save>,
    pending: Option<Save>,
    retry: Option<Instant>,
    message: &'static str,
    blocked: bool,
}
fn path(name: &str) -> PathBuf {
    Save::path().with_file_name(format!("profile-{name}.pending"))
}
fn backup(name: &str, version: u64, save: &Save) -> std::io::Result<()> {
    let p = path(name);
    fs::create_dir_all(p.parent().unwrap())?;
    let temp = p.with_extension("writing");
    fs::write(&temp, format!("{version}\n{}", save.encode()))?;
    fs::rename(temp, p)
}
impl Cloud {
    pub fn active(&self) -> bool {
        !self.token.is_empty()
    }
    pub fn open(&mut self, first: bool) {
        while get_char_pressed().is_some() {}
        self.create = first;
        self.pass.clear();
        self.password = false;
        if !self.active() {
            self.message = ""
        }
    }
    pub fn change(&mut self, save: &Save) -> std::io::Result<()> {
        self.pending = Some(save.clone());
        backup(&self.name, self.version, save)
    }
    pub fn busy(&self) -> bool {
        self.job.is_some()
    }
    pub fn tick(&mut self) -> Option<Save> {
        if let Some(job) = &self.job {
            let reply = match job.try_recv() {
                Err(mpsc::TryRecvError::Empty) => return None,
                Err(_) => Err(0),
                Ok(x) => x,
            };
            self.job = None;
            match reply {
                Err(c) => {
                    self.message = match c {
                        10001 => "该账号已注册，请切换到登录",
                        10002 => "账号或密码有误",
                        10003 => "云端已有新版本，已保留本机副本。请重新登录",
                        401 => "会话已过期，退出并重新登录可继续同步",
                        429 => "操作太频繁，请稍后再试",
                        400 => "请检查系统时间与账号格式",
                        _ if self.active() => "网络异常，保留本机进度，稍后重试",
                        _ => "连接失败，请检查网络后重试",
                    };
                    self.pending = self.pending.take().or(self.saving.take());
                    self.blocked = matches!(c, 10003 | 401 | 10004);
                    self.retry = Some(Instant::now() + Duration::from_secs(12));
                }
                Ok(data) => {
                    self.message = "";
                    self.version = data["version"].as_u64()?;
                    if self.saving.take().is_some() {
                        if let Some(s) = &self.pending {
                            if backup(&self.name, self.version, s).is_err() {
                                self.message = "无法更新本机副本"
                            }
                        } else {
                            let _ = fs::remove_file(path(&self.name));
                        }
                    } else {
                        let saved = Save::parse(data["progress"].as_str()?)?;
                        self.name = data["username"].as_str()?.into();
                        self.token = data["token"].as_str()?.into();
                        self.blocked = false;
                        self.retry = None;
                        let file = path(&self.name);
                        if let Ok(old) = fs::read_to_string(&file) {
                            if let Some((v, body)) = old.split_once('\n') {
                                if let Some(p) = Save::parse(body) {
                                    if saved == p {
                                        let _ = fs::remove_file(file);
                                    } else if v.parse().ok() == Some(self.version) {
                                        self.pending = Some(p.clone());
                                        return Some(p);
                                    } else {
                                        let dest = file
                                            .with_extension(format!("conflict-{}", Uuid::new_v4()));
                                        if fs::rename(&file, dest).is_err() {
                                            self.message = "本机副本需要手动备份";
                                            self.blocked = true
                                        } else {
                                            self.message = "已载入云端进度，旧档已另存为冲突副本"
                                        }
                                    }
                                }
                            }
                        }
                        return Some(saved);
                    }
                }
            }
        }
        if self.active() && !self.blocked && self.retry.is_none_or(|s| Instant::now() >= s) {
            if let Some(save) = self.pending.clone() {
                self.saving = Some(save.clone());
                self.pending = None;
                self.job = Some(send(
                    "progress",
                    json!({"version":self.version,"progress":save.encode()}),
                    self.token.clone(),
                ));
                // Keep tracking the in-flight value until the remote confirms the update.
            }
        }
        None
    }
    pub fn entry(&self, ui: &Ui, title: bool) -> bool {
        let label = if self.active() {
            let state = if self.blocked || !self.message.is_empty() {
                "查看提示"
            } else if self.pending.is_some() || self.busy() {
                "同步中"
            } else {
                "已同步"
            };
            format!("{}  ·  {state}    P", self.name)
        } else {
            "登录 / 注册    P".into()
        };
        ui.button(
            &label,
            if title { 130. } else { 401. },
            if title { 477. } else { 33. },
            if title { 342. } else { 414. },
            44.,
            false,
        )
    }
    pub fn dialog(&mut self, ui: &Ui, save: &Save) -> bool {
        use KeyCode::*;
        ui.background(11, 0);
        rect(0., 0., 1280., 720., DARK, 0.47);
        card(331., 64., 618., 592.);
        ui.center("A   S   H   B   E   L   L", 640., 110., 17, GOLD);
        let busy = self.busy();
        let enter = is_key_pressed(Enter) || is_key_pressed(KpEnter);
        let back = is_key_pressed(Escape);
        if self.active() {
            ui.center(&self.name, 640., 190., 32, PALE);
            ui.center(
                &format!("主线进度    {} / 200", save.done),
                640.,
                254.,
                26,
                GOLD,
            );
            ui.center(
                if busy {
                    "正在同步"
                } else if self.message.is_empty() {
                    "云端存档已同步"
                } else {
                    self.message
                },
                640.,
                318.,
                19,
                MUTED,
            );
            ui.center("退出后将恢复这台设备的游客档", 640., 388., 19, MUTED);
            if ui.button("退出账号", 425., 450., 430., 54., false) && !busy {
                let _logout = send(
                    "sessions/logout",
                    json!({}),
                    std::mem::take(&mut self.token),
                );
                *self = Self::default();
                return true;
            }
            return ui.button("返回    ESC", 425., 525., 430., 53., true) || back || enter;
        }
        let switch = ui.button("账号登录", 392., 136., 238., 48., !self.create);
        let new = ui.button("注册并继承进度", 650., 136., 238., 48., self.create);
        if !busy && (switch || new) {
            self.create = new;
            self.message = ""
        }
        ui.center(
            if self.create {
                "新账号会继承当前游客档。请妥善保管密码，暂不支持找回。"
            } else {
                "登录会载入云端进度，游客档仍保留在本机。"
            },
            640.,
            224.,
            17,
            MUTED,
        );
        for (i, label) in [
            "账号    2 至 20 位字母、数字或下划线",
            "密码    8 至 128 位",
        ]
        .iter()
        .enumerate()
        {
            let y = 276. + i as f32 * 96.;
            ui.text(label, 393., y - 9., 17, GOLD);
            if !busy
                && is_mouse_button_pressed(MouseButton::Left)
                && Rect::new(392., y, 496., 54.).contains(ui.mouse)
            {
                self.password = i == 1
            }
            rect(392., y, 496., 54., 0x030911, 0.95);
            let focus = self.password == (i == 1);
            line(392., y + 53., 496., if focus { GOLD } else { MUTED });
            let mut value = if i == 0 {
                self.name.clone()
            } else {
                "*".repeat(self.pass.chars().count().min(30))
            };
            if focus && ui.time.fract() < 0.6 && !busy {
                value.push('|')
            }
            ui.text(&value, 409., y + 34., 23, PALE);
        }
        ui.center(
            if busy {
                "正在连接云端..."
            } else {
                self.message
            },
            640.,
            465.,
            18,
            GOLD,
        );
        let submit = ui.button(
            if self.create {
                "注册并同步    ENTER"
            } else {
                "登录    ENTER"
            },
            392.,
            488.,
            496.,
            52.,
            true,
        );
        let cancel = ui.button("返回    ESC", 392., 558., 496., 47., false);
        if busy {
            return false;
        }
        if back || cancel {
            self.pass.clear();
            return true;
        }
        if is_key_pressed(Tab) {
            self.password = !self.password
        }
        if is_key_pressed(Backspace) {
            if self.password {
                self.pass.pop();
            } else {
                self.name.pop();
            }
        }
        while let Some(c) = get_char_pressed() {
            if self.password {
                if !c.is_control() && self.pass.chars().count() < 128 {
                    self.pass.push(c)
                }
            } else if (c.is_ascii_alphanumeric() || c == '_') && self.name.len() < 20 {
                self.name.push(c)
            }
        }
        if enter && !self.password && !submit {
            self.password = true
        } else if enter || submit {
            if self.name.len() < 2 || self.pass.chars().count() < 8 {
                self.message = "请检查账号和密码长度"
            } else {
                let mut body =
                    json!({"username":self.name,"password":std::mem::take(&mut self.pass)});
                if self.create {
                    body["progress"] = json!(save.encode())
                }
                self.job = Some(send(
                    if self.create { "users" } else { "sessions" },
                    body,
                    String::new(),
                ))
            }
        }
        false
    }
}
#[cfg(test)]
fn call_health() -> Result<u64, String> {
    ureq::get("https://150.158.83.85/ashbell/api/v1/health")
        .timeout(Duration::from_secs(10))
        .call()
        .map_err(|e| e.to_string())?
        .into_json::<Value>()
        .map_err(|e| e.to_string())?["data"]["version"]
        .as_u64()
        .ok_or("invalid".into())
}
#[cfg(test)]
mod tests {
    use super::*;
    fn finish(cloud: &mut Cloud) -> Option<Save> {
        let started = Instant::now();
        loop {
            if let Some(save) = cloud.tick() {
                return Some(save);
            }
            if !cloud.busy() {
                return None;
            }
            assert!(started.elapsed().as_secs() < 12);
            std::thread::sleep(Duration::from_millis(12));
        }
    }
    #[test]
    #[ignore = "uses a local disposable server and temporary HOME"]
    fn desktop_sync() {
        let mut a = Cloud::default();
        let mut b = Cloud::default();
        let user = &Uuid::new_v4().simple().to_string()[..16];
        let pw = Uuid::new_v4().to_string();
        let one = Save {
            done: 1,
            ..Default::default()
        };
        let win = Save {
            done: 2,
            ..Default::default()
        };
        let login = || {
            send(
                "sessions",
                json!({"username":user,"password":pw}),
                String::new(),
            )
        };
        a.job = Some(send(
            "users",
            json!({"username":user,"password":pw,"progress":one.encode()}),
            String::new(),
        ));
        assert!(finish(&mut a) == Some(one.clone()));
        b.job = Some(login());
        assert!(finish(&mut b) == Some(one.clone()));
        a.change(&win).unwrap();
        finish(&mut a);
        assert_eq!(a.version, 2);
        b.change(&one).unwrap();
        finish(&mut b);
        assert!(b.blocked);
        let mut other = Cloud {
            job: Some(login()),
            ..Default::default()
        };
        assert!(finish(&mut other) == Some(win));
        assert!(call("sessions/logout", json!({}), &a.token).is_ok());
    }
    #[test]
    #[ignore = "queries production health endpoint"]
    fn production_tls() {
        assert_eq!(super::call_health(), Ok(2));
    }
}
