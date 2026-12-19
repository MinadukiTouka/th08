# TH08 Android 移植 v1.4.1

东方永夜抄 1.00d 的 Android 原生移植（非官方，GPL-3.0）。公开包不含本体游戏数据，内置简体中文 / 英文差分补丁。

## 下载

- `th08-1.4.1-android-apk.apk`（38,087,388 B，**不含 `th08.dat` / `thbgm.dat`**）
- `SHA256SUMS`

## 安装

公开包需要自备正版 1.00d 的 `th08.dat` 与 `thbgm.dat`：

1. 在手机内部存储建 **`Download/th08/`**，放入这两个文件（日文原版为基底）
2. 安装 APK，按提示授予「所有文件访问」（或在启动器里用「导入游戏文件」）
3. 状态显示游戏文件已找到后即可开始
4. 设置 →「游戏内文本的语言」切换 日文原版 / 简体中文 / English

公开包只带差分补丁，不含本体数据；full 包自带日文本体和差分。

## 本版内容

- **修复 Android 启动黑屏后闪退：`Error in create_window_surface: BadAlloc`**
  - 根因：wgpu 默认实例同时启用 Vulkan 与 GLES，`create_surface` 会要求两个后端同时连接同一个 `ANativeWindow`；部分驱动被 Vulkan 占用后 EGL 创建窗口表面返回 `EGL_BAD_ALLOC`，导致没有可用表面
  - 修复：Android 改为**一次只初始化一个后端**；优先 Vulkan，失败则完整释放后回退 GLES/EGL（Android 5 无 Vulkan，走 GLES）；重建窗口表面时先释放旧表面
- 保留简体中文剧情对话 GBK 修复、删除跟随手指的红色圆圈
- 保留 Android 5.0（API 21）支持、miniaudio/OpenSL ES 音频、GLES 3.0 要求
- 保留 1.3.0 的语言选择、内置中英差分、作弊移动、`.rpyv`、左右手等功能

差分数据仅适用于日文原版 1.00d 基底。详见 README 的免责声明。
