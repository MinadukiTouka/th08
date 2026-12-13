# TH08 Android 移植 v1.4.0

东方永夜抄 1.00d 的 Android 原生移植（非官方，GPL-3.0）。公开包不含本体游戏数据，内置简体中文 / 英文差分补丁。

## 下载

- `th08-1.4.0-android-apk.apk`（37,912,133 B，**不含 `th08.dat` / `thbgm.dat`**）
- `SHA256SUMS`

## 安装

公开包需要自备正版 1.00d 的 `th08.dat` 与 `thbgm.dat`：

1. 在手机内部存储建 **`Download/th08/`**，放入这两个文件（日文原版为基底）
2. 安装 APK，按提示授予「所有文件访问」（或在启动器里用「导入游戏文件」）
3. 状态显示游戏文件已找到后即可开始
4. 设置 →「游戏内文本的语言」切换 日文原版 / 简体中文 / English

公开包只带差分补丁，不含本体数据；full 包自带日文本体和差分。

## 本版内容

- **最低 Android 5.0（API 21）**，要求 GLES 3.0
- Android 音频改用 miniaudio：Android 8+ 用 AAudio，Android 5–7 用 OpenSL ES
- NDK API 21 编译，native 库旧式解压打包
- 保留 1.3.0 的语言选择、内置中英差分、作弊移动、`.rpyv`、左右手等功能

差分数据仅适用于日文原版 1.00d 基底。详见 README 的免责声明。
