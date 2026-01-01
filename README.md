# Screenshot Cleaner

一个Rust命令行工具，用于删除Windows电脑中指定日期之前的屏幕截图。

## 功能

- 通过日期格式（年_月_日）删除指定日期之前的所有截图
- 支持常见的图片格式（PNG、JPG、JPEG、BMP、GIF、TIFF）
- 基于文件创建日期进行筛选
- 提供预览模式，先显示将要删除的文件
- 支持自定义截图文件夹路径

## 安装步骤

### 1. 安装Rust
如果还没有安装Rust，请先安装：
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh