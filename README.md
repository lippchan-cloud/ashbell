# 灰烬之钟 · Ashbell

![标题画面](docs/title.png)

守夜钟响了十三下，你从死人堆里醒来，手中还攥着弟弟的红围巾。沿着二十座钟楼追踪他的下落，在最后一次钟响前找回被夺去的记忆。

《灰烬之钟》是一款支持离线游玩和云端存档的中文 3D 动作 RPG，使用 Rust 与 Macroquad 制作。主线分为 20 幕、200 个短章。每章有一段独立剧情与一场或多波战斗，使用 11 种场景，组合决斗、伏击、坚守、落雷、援军和领主战等 10 类规则。每幕第十章是一场有半血强化的首领战。各幕共用战斗系统，首领共享骨架与部分招式。

实时三维角色、武器、石台和建筑由 Rust 生成。战斗采用透视镜头、动态阴影、金属高光、火盆照明和受击闪光。远景与封面使用预先制作的画面。可沿场地纵深避开落雷和飞弹，翻滚绕后。章节沿用原作的短篇推进结构。

[下载 2.0.0](https://github.com/lippchan-cloud/ashbell/releases/tag/v2.0.0) · [项目主页](https://lippchan-cloud.github.io/#ashbell)

## 安装与启动

| 平台 | 操作 |
| --- | --- |
| Apple 芯片或 Intel Mac，macOS 11 起 | 打开 `Ashbell-2.0.0-macOS-Universal.pkg`，按向导安装到“应用程序”。本地交付目录还有可直接运行的 `Ashbell-3D.app`。 |
| Windows 10 或 11，x64 | 运行 `Ashbell-2.0.0-Windows-x64-Setup.exe`。默认安装到当前用户目录，建立桌面和开始菜单快捷方式。 |

安装完成后，游客可在离线状态游玩，无需安装 Rust。macOS 应用采用本地 ad hoc 签名，PKG 未经开发者证书签名或 Apple 公证。Windows 安装包未使用 Authenticode 签名。系统可能显示来源提示。校验和见同目录的 `SHA256SUMS.txt`。

如 macOS 阻止打开，请先核对下载来源和 SHA-256，仅在确认可信后按 [Apple 的说明](https://support.apple.com/zh-cn/102445)处理。无需关闭系统安全保护。更新前退出旧版，1.0 存档可沿用。

## 登录和云存档

在标题页或营地按 **P**，或者在第一章首通后选择注册。可按 **Esc** 跳过，继续使用游客档。账号由 2 至 20 位英文字母、数字或下划线组成，密码为 8 至 128 个字符。按 **Tab** 切换输入框，按 **Enter** 提交。请使用独立密码，暂不支持找回。《灰烬之钟》使用独立账号，不与其他游戏互通。

- 注册继承当前游客进度。登录已有账号会载入云端进度，退出恢复原游客档。重启游戏后默认使用游客档，需要重新登录。
- 通关、换装和调整设置后自动上传。切换设备前请等营地显示“已同步”。不保存战斗中的即时位置。
- 断网时在本机保留待传副本并重试。重新登录同一账号时继续上传版本匹配的副本。若其他设备已经更新，上传暂停。重新登录会保留本机冲突副本并载入云端版本。副本在游客档同目录，文件名含 `conflict-`。
- 登录会经 HTTPS 发送账号、密码，注册和同步时会发送存档。服务保存加盐密码摘要、账号和游戏进度。详见[账号服务与接口](server/README.md)。

![登录界面](docs/login.png)

## 第一次战斗

按两次 **Enter** 可从标题进入第一章。按住 **D** 走近敌人，然后停步并按住 **J**。第二段剑招上挑，第三段击退。敌人头顶出现红色感叹号时看下方的细条，快满时按 **L** 弹反。敌人带盾时，绕到背后，或者按住 **K** 蓄力，看到金光后松开。绿条是体力，金条是怒气。

![对战画面](docs/combat.png)

| 按键 | 作用 |
| --- | --- |
| W、A、S、D 或方向键 | 在场地内全向移动，停步时自动面向最近敌人 |
| Z、X / C | 向两侧转动镜头 / 复位 |
| J 或鼠标左键 | 按住连续轻击 |
| K 或鼠标右键 | 蓄力重击，消耗体力，能快速破势 |
| 空格 | 朝移动方向翻滚，可取消攻击并短暂无敌 |
| L | 弹反近战或反射飞弹 |
| U | 怒气充满后释放范围攻击 |
| E | 使用药剂，恢复一半生命 |
| Esc / H | 暂停或查看操作，在暂停菜单按 B 返回营地 |
| M / F11 | 声音开关 / 全屏切换 |

打开设置后按 **F** 切换标准和剧情难度，剧情难度降低受伤量并延长预警。按 **V** 关闭震屏与全屏受击闪光。

## 营地和养成

![营地](docs/camp.png)

每章首通提升一级并获得一个属性点。**1、2、3** 依次增加力量、体魄、灵巧，**R** 免费洗点。**Q** 在长剑、双刃和重锤之间切换。长剑弹反回血，双刃攒怒更快，重锤能让目标硬直更久。

击败每幕领主后自动装备一件新信物，**T** 可循环选择已经解锁的信物。左右键在已解锁章节中翻页，**A / D** 跨幕，**Tab** 回到最新章。重玩保留养成进度，每章只发放一次首通奖励。

![最终幕领主](docs/boss.png)

![雪岭战场](docs/snow.png)

### 存档与卸载

游客进度、属性和设置自动保存在本机。战斗中途退出会从该章开始处重试。主存档损坏时，游戏会尝试读取同目录的 `campaign.bak`。

- macOS 存档在 `~/Library/Application Support/Ashbell/campaign.save`。移除应用可将 Ashbell.app 移到废纸篓。
- Windows 存档在 `%LOCALAPPDATA%\Ashbell\campaign.save`。从“已安装的应用”卸载，或运行安装目录里的 `Uninstall-Ashbell.exe`。

## 开发

已使用 Rust 1.101.0 构建。素材、字体和章节数据均嵌入程序。常规构建无需重做素材。

```sh
cargo test --locked
cargo run --release --locked
```

运行账号集成测试的方法见 [server/README.md](server/README.md)。

在 macOS 上重建双平台安装包需 Xcode 命令行工具、Rust、LLVM-MinGW、NSIS 的 makensis 及 Python 3，确保交叉工具在 PATH 中。脚本默认使用项目内的 target 目录。

```sh
rustup target add aarch64-apple-darwin x86_64-apple-darwin x86_64-pc-windows-gnullvm
cargo fetch --locked
bash packaging/release.sh
```

- `packaging/macos-pkg.sh` 默认创建本地签名版本。正式发行应先在本机钥匙串配置 Developer ID Application、Developer ID Installer 以及 notarytool，再通过 ASHBELL_SIGNING=developer-id、ASHBELL_APP_IDENTITY、ASHBELL_INSTALLER_IDENTITY 和 ASHBELL_NOTARY_PROFILE 启用签名和公证。
- `src/battle.rs` 包含固定步长战斗、敌人行为与 200 章自动对战测试。`src/book.rs` 管理属性、信物和存档。
- `src/knight.rs` 生成角色骨架、动作和建筑，`src/arena.rs` 与着色器绘制三维场景，`src/ui.rs` 绘制界面，`src/sound.rs` 合成战斗音效。
- `assets/chronicle.txt` 每幕以井号开始，后接 10 个章节。新增文字后用安装了 fontTools 的 Python 运行 `python3 packaging/font.py /path/to/NotoSerifSC-variable.ttf`，重新生成字体和字形清单。
- 运行程序并传入 `--screens`，会在当前工作目录写入 23 张 QA 画面并退出。请使用空目录，避免覆盖既有截图。该模式不读写玩家存档。
- [测试记录](docs/verification.md) · [美术与音频记录](docs/art-direction.md) · [字体许可证](assets/OFL.txt) · [第三方依赖声明](docs/NOTICES.txt)
