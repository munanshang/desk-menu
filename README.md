# Desk Menu

一款面向家庭日常使用的 Windows 桌面应用启动中心，使用 Rust + egui 构建。

## 功能

- 自动整理开始菜单、桌面及自定义目录中的应用，过滤安装器、开发组件、示例和重复入口
- 自动隐藏 Desk Menu 自身，不出现在可启动应用列表中
- 中文、拼音首字母及应用名称模糊搜索
- 全部应用、腾讯应用宝、游戏休闲、日常软件、实用工具、影音娱乐、收藏、最近使用分类
- 腾讯应用宝电脑版 APK 应用适配，自动读取已安装应用、版本、图标及官方启动参数
- 收藏、启动次数统计、右键菜单（启动 / 打开目录）
- 五套暖色主题，自适应多列卡片网格
- GitHub Release 自动更新：启动时自动检查并下载、SHA-256 校验、一键重启更新
- 国内更新镜像回退：gh-proxy、ghproxy.net、GitHub 直连、ghfast

## 环境

- Windows 10 / 11
- Rust stable（MSVC 工具链）

## 构建与运行

```powershell
cargo build --release
.\target\release\desk-menu.exe
```

程序不提供批处理启动文件。推荐从 [GitHub Releases](https://github.com/munanshang/desk-menu/releases) 下载并运行 `DeskMenu-Setup-<版本>.exe` 安装程序；默认安装到当前用户目录，无需管理员权限，并自动创建开始菜单快捷方式和卸载程序。安装完成后可直接运行生成的 `desk-menu.exe`。

## 数据位置

配置文件和扫描缓存保存在 `%APPDATA%\DeskMenu`。
已下载的安装程序更新缓存保存在 `%LOCALAPPDATA%\DeskMenu\updates`。

## 发布与自动更新

推送 `v*` 标签会触发 [release workflow](.github/workflows/release.yml)，在 Windows 上测试、构建并发布以下文件：

- `DeskMenu-Setup-<版本>.exe`：由 [Inno Setup 脚本](installer/desk-menu.iss) 生成的 Windows 安装程序
- `latest.json`
- `SHA256SUMS.txt`

```powershell
git tag v0.2.5
git push origin v0.2.5
```

应用启动时会读取 GitHub Release 最新版本。发现新版本后会自动通过多条线路下载新的安装程序，校验 SHA-256 后显示更新提示；点击“立即更新”会运行安装程序静默升级并重新启动。也可以在“设置 → 软件更新”中手动检查或关闭自动检查。

> v0.2.2 及更早版本使用旧的裸程序更新格式，需要手动安装一次 v0.2.3 或更新版本；之后即可使用安装程序自动更新。

## 说明

- 腾讯应用宝分类只显示通过应用宝安装的 APK 应用；应用宝商店本身仍保留在“全部应用”和“日常软件”中。
- 未安装腾讯应用宝时，应用宝分类为空，不影响其他功能。

## 许可

[MIT](LICENSE)
