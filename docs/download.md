---
title: 下载
description: 获取最新版 Desk Menu Windows 安装程序。
---

# 下载 Desk Menu

Desk Menu 是一款免费、开源的 Windows 桌面应用启动中心。安装程序、版本说明与文件校验值均发布在 GitHub Releases。

<div class="dm-download-panel">
  <div>
    <strong>Desk Menu for Windows</strong>
    <span>前往 GitHub Releases，在最新版本中下载 <code>DeskMenu-Setup-*.exe</code> 安装程序。</span>
  </div>
  <a class="dm-doc-button" href="https://github.com/munanshang/desk-menu/releases/latest" target="_blank" rel="noopener noreferrer">前往下载最新版</a>
</div>

## 系统要求

| 项目 | 要求 |
| --- | --- |
| 操作系统 | 64 位 Windows 10 / Windows 11 |
| 安装权限 | 不需要管理员权限，默认安装到当前用户目录 |
| 磁盘空间 | 建议至少预留 30 MB |
| 网络 | 自动检查更新与查看更新日志时需要访问 GitHub |

## 安装步骤

1. 打开 [GitHub Releases](https://github.com/munanshang/desk-menu/releases/latest)，在最新版本的 **Assets** 中下载 `DeskMenu-Setup-<版本>.exe`。
2. 双击安装程序，按照向导完成安装。安装程序会自动创建开始菜单快捷方式，也可选择创建桌面快捷方式。
3. 安装完成后启动 Desk Menu。首次启动会自动扫描开始菜单、桌面以及已适配的腾讯应用宝 APK。
4. 默认开启 **开机自动启动**。关闭窗口后应用驻留系统托盘，左键点击托盘图标即可恢复。

::: tip 只下载安装程序
GitHub Release 中可能同时提供 `latest.json` 和 `SHA256SUMS.txt`，它们用于更新校验，不需要手动下载运行。
:::

## 校验安装包

每个 Release 都提供 `SHA256SUMS.txt`。下载安装程序后，可以在 PowerShell 中核对文件摘要：

```powershell
Get-FileHash .\DeskMenu-Setup-版本号.exe -Algorithm SHA256
```

将输出的 SHA-256 与 Release 中的 `SHA256SUMS.txt` 对照即可。

## 更新与卸载

- **更新**：应用启动时会自动检查 GitHub 新版本，但不会自动下载。发现新版本后，点击左下角版本号右侧的“新版本”，在弹出的进度窗口中查看下载进度；校验完成后点击“重启更新”。
- **卸载**：建议先从托盘菜单选择“退出”，再到 Windows“已安装的应用”中卸载 Desk Menu，或使用开始菜单里的卸载快捷方式。
- 卸载后，保存在 `%APPDATA%\DeskMenu` 中的个人配置和启动记录不会被自动删除，可在确认不再使用后手动清理。

想进一步了解各个功能，可以继续阅读[快速开始](/guide/getting-started)或查看[常见问题](/guide/faq)。
