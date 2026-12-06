<div align="center">

# Kindlia

Novelia（轻小说机翻机器人）的纯 Rust Kindle 墨水屏原生阅读客户端，底层复用自 [KinNovel](https://github.com/mmnnwjw/KinNovel)。

[![Version](https://img.shields.io/badge/version-1.3.1-blue.svg)](https://github.com/mmnnwjw/Kindlia/releases)
[![License: GPL-3.0](https://img.shields.io/badge/license-GPL--3.0-green.svg)](LICENSE)
[![Platform](https://img.shields.io/badge/%E5%B9%B3%E5%8F%B0-Kindle%20%2B%20KUAL-informational)]()
[![Rust](https://img.shields.io/badge/rust-2021%20edition-lightgrey.svg)]()

<p align="center">
  <img src="https://chn.picui.cn/20212/2026/12/06/6b144ca3c527e.png" width="23%" alt="书架：继续阅读与云端收藏夹">
  <img src="https://chn.picui.cn/20212/2026/12/06/6b144ca438066.png" width="23%" alt="阅读器：译文排版与首行缩进">
  <img src="https://chn.picui.cn/20212/2026/12/06/6b144ca3a141a.png" width="23%" alt="阅读菜单：目录、进度与阅读调节">
  <img src="https://free.picui.cn/free/20212/2026/10/30/6ae44ac7e01d4.png" width="23%" alt="阅读统计：阅读时长、页数与书籍排行">
</p>

[快速安装](#快速安装) • [核心能力](#核心能力) • [反代与更新](#反代网关与应用内更新) • [配置与字体](#配置与字体) • [自行构建](#自行构建) • [文档与许可](#文档与许可)

</div>

---

## 快速安装

前置要求：已越狱的 Kindle 设备，并已安装 **[KUAL](https://www.mobileread.com/forums/showthread.php?t=203326)**。

1. 从 [Releases 页面](https://github.com/mmnnwjw/Kindlia/releases) 下载最新压缩包（如 `kindlia-1.3.1.zip`）。
2. 连接 Kindle 至电脑，解压并将 `kindlia` 目录完整拷贝到 **`/mnt/us/extensions/`**：
   ```text
   /mnt/us/extensions/kindlia/
   ├── bin/
   │   ├── kindlia
   │   └── kindlia.sh
   ├── config.xml
   ├── menu.json
   └── config.example.toml
   ```
3. 安全弹出设备并在 Kindle 上打开 **KUAL → Kindlia** 启动。

> 升级时退出 Kindlia 直接覆盖解压即可，用户配置、登录会话、字体、本地书架与阅读进度会自动保留。Kindlia 与 KinNovel 运行目录相互独立，启动脚本内置互斥锁，可在同一台设备上共存安装。

---

## 核心能力

| 栏目 | 主要功能 |
| :--- | :--- |
| **书架** | 默认直达「全部收藏」书籍列表，工具栏快速切夹/排序/建夹，一键导出云端收藏（TXT/JSON），继续阅读卡片 |
| **历史** | 直接展示云端阅读历史、章节更新提示与同步进度、暂停/恢复记录与清理 |
| **发现** | Web/文库/排行统一双层控件栏、持久搜索栏与历史词条、多条件筛选与排行浏览 |
| **我的** | 账号与网关状态卡片、已缓存 EPUB 本地阅读与长按删除、统计清理、分组设置与更新 |

- **墨水屏原生栈**：纯 Rust 直接操作 `/dev/fb0` 与硬件刷新控制器，针对 REAGL 黑白屏适配低残影刷新与轻量按压反馈，支持原生翻页动画、可调动画阶数、定时全刷清残影、左上角长按截图、右下角长按全刷、原生标题栏自动隐藏/恢复、前光调节、休眠书封与锁屏 PIN。
- **Novelia 生态接入**：支持登录与令牌刷新（不保存明文密码）、云端收藏/历史同步、Web 与文库阅读以及书籍评论区（浏览、发帖、回复与编辑删除）。
- **多译源与排版**：支持在设置与阅读菜单中快捷切换 Sakura / GPT / 有道 / 百度与纯译文、纯原文、中日对照；可调字号、字重微调（`-4..+4`）、行高、段距、首行缩进、页边距与横竖屏方向。
- **EPUB 与离线阅读**：支持 EPUB2 NCX / EPUB3 nav 目录、无目录标题前置彩页/整页插图自动归并及空白衬页剔除、主流 CSS 选择器、跨文件注释与栅格/SVG 封面；支持文库 EPUB 下载进度提示、相邻章节预加载、离线缓存阅读与本机统计；阅读器可按需配置「载入含插图页时全刷」（默认关闭）。
- **功能边界**：专注读者端浏览与阅读；小说投稿、术语表维护及独立论坛板块请通过 Novelia 网页端操作。

---

## 反代网关与应用内更新

- **可选 Cloudflare Worker 反代**：客户端默认直连源站。若直接访问源站或外部图床受阻，可零成本部署仓库附带的 Cloudflare Worker 网关（支持 JSON 压缩回源、图片边缘缓存与文库断点续传），详见 **[docs/GATEWAY.md](docs/GATEWAY.md)**，部署后在「我的 → 设置 → 网络」填入地址与密钥即可启用。
- **应用内更新**：在「我的 → 检查更新」并行检查 GitHub Releases 与 R2 镜像，所有更新包均经 SHA256 与独立 Ed25519 签名校验后原地替换，完整保留个人数据，详见 **[docs/UPDATES.md](docs/UPDATES.md)**。

---

## 配置与字体

所有配置、缓存、字体与阅读数据均保存在 `/mnt/us/extensions/kindlia/`。

- **自定义字体**：将 `.ttf` / `.otf` / `.ttc` 文件放入 `/mnt/us/extensions/kindlia/fonts/`，在「我的 → 设置 → 阅读 → 字体」扫描选取。
- **配置说明**：常用项均可直接在应用内修改；`config.toml` 的完整字段与默认值见 **[config.example.toml](config.example.toml)**。如需手动启用反代网关，可在 `config.toml` 中添加：
  ```toml
  gateway_enabled = true
  gateway_url = "https://reader.example.com"
  gateway_key = "your-worker-gateway-token"
  ```

---

## 自行构建

工程独立，不依赖 KinNovel 本地源码目录。环境需安装 Rust (edition 2021)、Python 3、`cargo-zigbuild` 与 Python `ziglang`（目标 `armv7-unknown-linux-musleabihf`）。

```powershell
cd rust
.\build.ps1 check       # 代码与类型检查
.\build.ps1 host-test   # 宿主机单元测试
.\build.ps1 kindle      # 交叉编译 Kindle ARMv7 musl 目标
cd ..
python tools/package_release.py   # 生成 dist/kindlia-1.3.1.zip
```

*(Linux / macOS / Git Bash 下对应使用 `rust/build.sh`)*

---

## 文档与许可

- 文档：[反代搭建教程](docs/GATEWAY.md) · [应用内更新与 R2](docs/UPDATES.md) · [协议核对](docs/PROTOCOL.md) · [开发说明](docs/DEVELOPMENT.md) · [上游复用清单](docs/UPSTREAM-FILES.json) · [第三方声明](THIRD-PARTY-NOTICES.md)
- 协议：基于 **[GNU General Public License v3.0](LICENSE)** (GPL-3.0-or-later) 开源。
