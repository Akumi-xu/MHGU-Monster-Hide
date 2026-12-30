## [当前源码 / Current source · v0.3-Relink](relink/BUILD.md)

`monster-hide` · [源码 / Code](relink/01_plugins/monster_hide/src/lib.rs) · [构建说明 / Build guide](relink/BUILD.md)

本次更新仅同步 Relink 正式版源码和构建资料。安装包与 Release 保持原样，下方既有下载对应各自标注的版本。构建所需的游戏资源、工具链和私有输入请在本地准备。

This update adds the current Relink source and build notes only. Existing packages and releases retain their listed versions. Supply the required game assets, toolchain and private inputs locally.

---

# 怪物显隐

[怪物显隐](https://github.com/Akumi-xu/MHGU-Monster-Hide/releases/download/archive-2026-11-14/MHGU-Monster-Hide.zip) · [发布说明](https://github.com/Akumi-xu/MHGU-Monster-Hide/releases/tag/archive-2026-11-14)


[完整源码与功能说明](01_plugins/monster_hide/)。包内提供安装说明；安装包按原样保存。

构建：克隆到纯 ASCII 路径，准备 Rust nightly、rust-src、cargo-mhgu-forge 1.5.0、ARM GNU Toolchain 和 Python 3。进入本目录后运行：

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\06_tools\build.ps1 -Project monster_hide
python .\06_tools\patches\pack_monster_hide.py
```

2026-11-14 上传已有安装包与当前源码快照；ZIP 完整性及包内 NRO 重定位检查通过，本次未重新编译或进行游戏测试。Eden / Switch 需要另装兼容的 Forge 前置；源码快照不保证与历史二进制逐字节复现。

仓库保存展开的源码与构建材料；安装包统一从 Release 下载。历史版本及标签保持原样。
