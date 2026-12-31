# 灰烬之钟存档服务

客户端访问 [HTTPS 健康检查](https://150.158.83.85/ashbell/api/v1/health)。桌面游戏与本服务使用[版本化接口](openapi.json)。接口仅供游戏客户端使用。游客模式无需联网，桌面端没有内置服务端密钥。

| 请求 | 行为 |
| --- | --- |
| POST users | 注册，校验并继承游客档，创建会话 |
| POST sessions | 校验密码，加载账号进度与版本 |
| PUT progress | 校验会话和期望版本，写入后增加版本 |
| POST sessions/logout | 撤销该会话 |

请求带 UUID v4、毫秒时间戳和 request 对象。客户端在 Authorization 头发送 Bearer 凭据。服务端检查五分钟时差及重复请求。它使用 TLS 和会话鉴权，不向可分发程序下发静态签名密钥。业务错误使用 HTTP 200，code 10001 至 10004 分别表示重名、凭据错误、版本冲突或进度回退、存档非法。协议错误按 HTTP 状态码返回。服务端只记录请求标识、限定的路由、耗时与结果码。

账号限定为 2 至 20 个 ASCII 字母、数字或下划线。注册和登录不区分账号大小写，密码长度为 8 至 128 个字符。每个口令用独立盐和 Argon2id 计算，参数为 32 MiB、3 轮、单通道。会话随机生成，仅摘要驻留服务端内存，退出、服务重启或 24 小时后失效。密码和会话凭据均不写入客户端存档。受限于离线游戏设计，服务检查章节上限、点数、信物解锁、武器、设置和版本，不验证玩家的战斗过程。

## 本地验证

状态文件存放在当前工作目录。仅在独立的私有目录启动单个进程，测试使用临时目录。

```sh
# 从仓库根目录执行
cargo build --release --locked --manifest-path server/Cargo.toml
repo="$PWD"
work=$(mktemp -d)
(cd "$work" && ASHBELL_PORT=18649 exec "$repo/server/target/release/ashbell-cloud") &
pid=$!
python3 server/probe.py http://127.0.0.1:18649
cargo test --release --locked desktop_sync -- --ignored
kill "$pid"
```

## Linux 运行

使用 systemd 的 DynamicUser 和 StateDirectory。服务只监听 127.0.0.1:18647。安装二进制和 ashbell.inc 到 /opt/ashbell/releases/2.0.0，使用 /opt/ashbell/current 指向当前版本。安装 ashbell.service 后，在现有 HTTPS 虚拟主机内单独 include /opt/ashbell/current/ashbell.inc。变更前备份配置，执行 nginx -t 后再平滑重载，确认健康检查与原游戏的 HTTP 状态。

账号文件位于 /var/lib/ashbell，目录模式 0700，文件模式 0600，不属于发布目录。升级或回退前停服做一致性备份，切换 current 后重启 ashbell.service。部署和证书维护分别进行，沿用服务器已有的 HTTPS 证书续期任务。重新启动后玩家需要重新登录。服务按单写入进程设计，适合小规模独立游戏。

```sh
rustup target add x86_64-unknown-linux-musl
CARGO_TARGET_X86_64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld cargo build --release --locked --manifest-path server/Cargo.toml --target x86_64-unknown-linux-musl
```
