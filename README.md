# 灰烬之钟 · Ashbell

![标题画面](docs/title.png)

守夜钟响了十三下，你从死人堆里醒来，手中还攥着弟弟的红围巾。沿着二十座钟楼追踪他的下落，在最后一次钟响前找回被夺去的记忆。

《灰烬之钟》是一款中文单机横版动作 RPG，使用 Rust 与 Macroquad 制作。主线分为 20 幕、200 个短章。每章有一段独立剧情与一场或多波战斗，使用 11 种场景，组合决斗、伏击、坚守、落雷、援军和领主战等 10 类规则。每幕第十章是一场有半血强化的首领战。各幕共用战斗系统，首领共享骨架与部分招式。

## 安装与启动

| 平台 | 操作 |
| --- | --- |
| Apple 芯片或 Intel Mac，macOS 11 起 | 打开 `Ashbell-1.0.0-macOS-Universal.pkg`，按向导安装到“应用程序”。本地交付目录还有可直接运行的 `Ashbell.app`。 |
| Windows 10 或 11，x64 | 运行 `Ashbell-1.0.0-Windows-x64-Setup.exe`。默认安装到当前用户目录，建立桌面和开始菜单快捷方式。 |

安装完成后无需联网或安装 Rust。macOS 应用采用本地 ad hoc 签名，PKG 未经开发者证书签名或 Apple 公证。Windows 安装包未使用 Authenticode 签名。系统可能显示来源提示。校验和见同目录的 `SHA256SUMS.txt`。

## 第一次战斗

按两次 **Enter** 可从标题进入第一章。按住 **D** 走近敌人，然后停步并按住 **J**。第二段剑招上挑，第三段击退。敌人头顶出现红色感叹号时看下方的细条，快满时按 **L** 弹反。敌人带盾时，绕到背后，或者按住 **K** 蓄力，看到金光后松开。绿条是体力，金条是怒气。

![对战画面](docs/combat.png)

| 按键 | 作用 |
| --- | --- |
| A、D 或左右方向键 | 移动，停步时自动面向最近敌人 |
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

![第二幕首领](docs/boss.png)

### 存档与卸载

进度、属性和设置自动保存在本机。战斗中途退出会从该章开始处重试。主存档损坏时，游戏会尝试读取同目录的 `campaign.bak`。

- macOS 存档在 `~/Library/Application Support/Ashbell/campaign.save`。移除应用可将 Ashbell.app 移到废纸篓。
- Windows 存档在 `%LOCALAPPDATA%\Ashbell\campaign.save`。从“已安装的应用”卸载，或运行安装目录里的 `Uninstall-Ashbell.exe`。

## 开发

已使用 Rust 1.101.0 构建。素材、字体和章节数据均嵌入程序。常规构建无需重做素材。

```sh
cargo test --locked
cargo run --release --locked
```

在 macOS 上重建双平台安装包需 Xcode 命令行工具、Rust、LLVM-MinGW、NSIS 的 makensis 及 Python 3，确保交叉工具在 PATH 中。脚本默认使用项目内的 target 目录。

```sh
rustup target add aarch64-apple-darwin x86_64-apple-darwin x86_64-pc-windows-gnullvm
cargo fetch --locked
bash packaging/release.sh
```

- `src/battle.rs` 包含固定步长战斗、敌人行为与 200 章自动对战测试。`src/book.rs` 管理属性、信物和存档。
- `src/knight.rs` 绘制角色骨架与动作，`src/ui.rs` 绘制场景和界面，`src/sound.rs` 合成战斗音效。
- `assets/chronicle.txt` 每幕以井号开始，后接 10 个章节。新增文字后用安装了 fontTools 的 Python 运行 `python3 packaging/font.py /path/to/NotoSerifSC-variable.ttf`，重新生成字体和字形清单。
- 运行程序并传入 `--screens`，会在当前工作目录写入 10 张 QA 画面并退出。请使用空目录，避免覆盖既有截图。该模式不读写玩家存档。
- [测试记录](docs/verification.md) · [美术与音频记录](docs/art-direction.md) · [字体许可证](assets/OFL.txt) · [第三方依赖声明](docs/NOTICES.txt)
