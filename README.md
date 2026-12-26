# Desk Menu

一款面向家庭日常使用的 Windows 桌面应用启动中心，使用 Rust + egui 构建。

## 功能

- 自动整理开始菜单、桌面及自定义目录中的应用，过滤安装器、开发组件、示例和重复入口
- 自动隐藏 Desk Menu 自身，不出现在可启动应用列表中
- 中文、拼音首字母及应用名称模糊搜索
- 全部应用、腾讯应用宝、游戏休闲、日常软件、实用工具、影音娱乐、收藏、最近使用分类
- 腾讯应用宝电脑版 APK 应用适配，自动读取已安装应用、版本、图标及官方启动参数
- 收藏、启动次数统计、右键菜单（启动 / 打开目录）
- 顶部“添加应用”打开弹窗表单，可直接填写、浏览程序并选择分类
- 五套暖色主题，自适应多列卡片网格
- GitHub Release 更新：启动时只检查新版本，点击版本号右侧“新版本”按钮后弹出下载进度窗口，校验完成可重启更新
- 更新后首次启动展示来自 GitHub Release 的更新日志，也可在设置中再次查看
- 系统托盘图标：关闭窗口后驻留托盘，左键恢复窗口，右键菜单可退出
- 开机自动启动设置默认开启，自启时在托盘后台运行
- 全局快捷键默认 Ctrl+Alt+Space，唤出与隐藏一键切换，可在设置中重新录制或关闭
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

## 发布与更新日志

推送 `v*` 标签会触发 [release workflow](.github/workflows/release.yml)，在 Windows 上测试、构建并发布以下文件：

- `DeskMenu-Setup-<版本>.exe`：由 [Inno Setup 脚本](installer/desk-menu.iss) 生成的 Windows 安装程序
- GitHub Release 的“更新日志”：从 [CHANGELOG.md](CHANGELOG.md) 中自动提取当前版本段落
- `latest.json`
- `SHA256SUMS.txt`

```powershell
git tag v1.0.2
git push origin v1.0.2
```

应用启动时会读取 GitHub Release 最新版本，但不会自动下载。发现新版本后，左下角版本号右侧会出现“新版本”按钮；点击后弹出应用内下载进度窗口，通过多条线路下载安装程序并实时显示百分比、大小和线路。校验 SHA-256 完成后，点击“重启更新”静默升级并重新启动。也可以在“设置 → 软件更新”中手动检查、查看更新日志或关闭自动检查。

更新生效后首次启动会自动展示当前版本在 GitHub Release 发布的更新日志；日志正文来自 Release，工作流发布的正文由更新的 `CHANGELOG.md` 中对应版本段落生成。

> v1.0.0 是重置发布历史后的首个正式版本。使用早期测试版本的用户建议手动安装一次 v1.0.0，之后即可通过安装程序更新。

## 官网与文档

官方网站和中文使用指南位于 [`docs/`](docs/index.md)，使用 [VitePress](https://vitepress.dev/) 构建。站点包含产品首页、下载页、快速开始、功能一览和常见问题。

```powershell
cd docs
npm ci
npm run docs:dev     # 本地预览
npm run docs:build   # 构建到 docs/.vitepress/dist
```

仓库附带 [Pages 部署工作流](.github/workflows/pages.yml)。在 GitHub 仓库的 **Settings → Pages** 中将 Source 设为 **GitHub Actions** 后，推送 `docs/` 改动会自动构建并发布，也可以在 Actions 中手动运行 **Deploy website**。官网使用自定义域名，预期访问地址为 `https://deskmenu.qishuai.top/`，构建使用根路径 `/`，域名记录保存在 [`docs/public/CNAME`](docs/public/CNAME)。

如果改用 GitHub 默认项目地址 `https://munanshang.github.io/desk-menu/`，构建前设置 `DOCS_BASE=/desk-menu/` 即可。日常代码推送不会触发版本发布，官网部署与版本发布相互独立。

## 说明

- 腾讯应用宝分类只显示通过应用宝安装的 APK 应用；应用宝商店本身仍保留在“全部应用”和“日常软件”中。
- 未安装腾讯应用宝时，应用宝分类为空，不影响其他功能。

## 许可

[MIT](LICENSE)
