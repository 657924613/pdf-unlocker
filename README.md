# PDF Unlocker 🔓

> 移除PDF文件的编辑限制密码 | Remove editing restrictions from PDF files

<p align="center">
  <img src="icon/icon.png" alt="PDF Unlocker Icon" width="128" height="128">
</p>

<p align="center">
  <a href="https://github.com/alinweii/pdf-unlocker/releases">
    <img src="https://img.shields.io/github/v/release/alinweii/pdf-unlocker?include_prereleases&label=latest" alt="Latest Release">
  </a>
  <a href="https://github.com/alinweii/pdf-unlocker/releases">
    <img src="https://img.shields.io/github/downloads/alinweii/pdf-unlocker/total" alt="Downloads">
  </a>
  <a href="https://github.com/alinweii/pdf-unlocker/blob/main/LICENSE">
    <img src="https://img.shields.io/github/license/alinweii/pdf-unlocker" alt="License">
  </a>
</p>

---

## ✨ 特性 Features

- **🔐 安全移除** - 轻松移除PDF的编辑/打印/复制限制
- **📄 批量处理** - 支持一次处理多个PDF文件
- **💾 记住目录** - 自动保存上次选择的输出目录
- **🎨 精美UI** - 现代简约设计风格
- **⬇️ 轻量下载** - 仅约4.6MB，无需安装
- **🔌 离线运行** - 内置WebView2，无须预装环境

---

## 📥 下载 Download

### Windows (.exe)

| 版本 | 大小 | 下载 |
|------|------|------|
| [pdf-unlocker.exe (latest)](https://github.com/alinweii/pdf-unlocker/releases/latest/download/pdf-unlocker.exe) | 4.6 MB | ⬇️ 下载 |

> ⚠️ Windows 10/11 已内置WebView2，如未安装程序会自动下载

---

## 🚀 使用说明 Usage

### 1. 运行程序
双击 `pdf-unlocker.exe` 即可运行

### 2. 添加文件
- 拖拽PDF文件到窗口
- 或点击"添加文件"按钮选择

### 3. 设置输出目录
（可选）点击"选择输出目录"按钮

### 4. 开始处理
点击"开始处理"按钮，完成后文件将保存为 `xxx_unlocked.pdf`

---

## 📷 界面预览 Screenshot

<p align="center">
  <img src=".github/screenshot.png" alt="Screenshot" width="400">
</p>

---

## 🛠️ 技术栈 Tech Stack

- **后端**: [Rust](https://www.rust-lang.org/) + [lopdf](https://github.com/J-F-Liu/lopdf)
- **前端**: HTML + CSS + JavaScript
- **框架**: [Tauri 2.x](https://tauri.app/)
- **构建**: Cross-compile for Windows

---

## 📝 许可证 License

MIT License - © 2026 alinweii

---

## 🙏 致谢 Thanks

- [lopdf](https://github.com/J-F-Liu/lopdf) - PDF处理库
- [Tauri](https://tauri.app/) - 跨平台应用框架
- [nanobanan](https://github.com/nanobanan) - 图标设计

---

<p align="center">
  Made with ❤️ by <a href="https://github.com/alinweii">alinweii</a>
</p>
