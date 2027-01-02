# 怪物显隐 / Monster Visibility · v0.3-Relink

[下载通用包 / Download ZIP](https://github.com/Akumi-xu/MHGU-Monster-Hide/releases/download/v0.3-Relink/MonsterVisibility_v0.3-Relink.zip) · [发布页 / Release](https://github.com/Akumi-xu/MHGU-Monster-Hide/releases/tag/v0.3-Relink) · [构建说明 / Build](https://github.com/Akumi-xu/MHGU-Monster-Hide/blob/v0.3-Relink/relink/BUILD.md)

`monster-hide` · MHGU 1.4.0 · MHGUXX-Relink

本版改用 Relink 运行时接口，不需要 Forge。修正存档配置目录的处理。Windows x64 在 Linux Wine 下与其他模块正反序混装并进入任务，未覆盖所有玩法分支。Android ARM64 仅交叉编译。

This build uses Relink runtime services without Forge and resolves settings in the game save slot. Windows x64 entered quests in both load orders under Wine. Not every gameplay path was exercised. Android ARM64 was cross-compiled only.

退出游戏并备份存档和配置，停用同功能旧版。将 ZIP 合并到当前 Relink 数据根目录，保留个人设置和启用顺序。启用 `monster-hide` 后重启。卸载时停用并移出该模块和随附的专用资源。

Exit the game and back up saves and settings. Disable older equivalents. Merge the ZIP into the active Relink data root, preserving personal settings and load order. Enable `monster-hide` and restart. To uninstall, disable the module and remove its folder and dedicated resources.

[操作、设置与限制 / Controls, settings and limitations](docs/guide-v0.3-Relink.txt)

---

## 旧版资料 / Previous versions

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
