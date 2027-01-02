# 原生框架评估

## 目标

复用同一 Rust 服务/存储契约，比较原生客户端。当前优先推进 egui/eframe 与 Apple HIG 界面；Slint 界面工作暂停，preview.4 保留为历史对照。两者尚未正式采用，Tauri 仍为过渡宿主。

## 当前候选

| 框架 | 已实现 | 限制 |
| --- | --- | --- |
| Slint1.18.1 | 目录/文件、二维码、权限、文本工具、记录、偏好、诊断和 ARM64 Android 适配 | preview.4 提供历史四平台包；真机、Windows 运行、macOS ARM64/旧系统验收待完成 |
| egui/eframe0.38.1 | Glow 分享/活动/设置、目录/文件、权限/二维码、工具、记录和持久化中英文偏好；ARM64 Android 适配 | 密钥/文本用原生输入框；真机与部分桌面运行门槛待完成；无软件渲染回退和 iOS 适配 |
| Tauri | 已发布的桌面/Android 流程与平台适配 | WebView 依赖；Windows 离线启动问题 |

原生试验内嵌网页资源，不带浏览器引擎。功能、字体和渲染器不同，不能只凭包体积判断性能胜负。

## 正式采用门槛

1. Android、Windows、Linux、macOS、iOS 可用应用适配和规定发布包，macOS 覆盖 Intel/Apple Silicon。过渡 iOS 分发不代表 egui iOS 已可采用。
2. 正确的存储授权、生命周期、权限、安全发布和清理。
3. 目标系统键盘、中文输入法、读屏、焦点、字体和显卡验证。
4. 依赖许可、兼容性、安装/签名身份连续性。
5. 同条件帧时间、输入延迟、空闲/RSS 和能耗测量。

桌面编译不提供 Android 授权和生命周期。egui ARM64 Android 候选已在 API36 模拟器的 ARM64 翻译环境中验证文本发布、后台分享和通知停止，不能替代 ARM64 真机或旧 Android 验收；Intel macOS 分享、范围下载和托盘控制已有验证；精确 Windows 运行、macOS ARM64/旧系统执行仍待验证，见[平台页](platforms.md)。

## 对照流程

先比较相同的目录选择、启停、地址/二维码和权限流程，再评估平台风格、功能覆盖、离线依赖和性能。详细证据本地保留，公共文档只写简明事实。未测试表示门槛未完成，不代表框架失败。

Iced、GPUI、Floem、Freya、Relm4 保留为研究候选，当前没有经过验证的应用。

## 构建与分发

先构建静态管理页面，再编译原生发布目标。见 [Slint](../apps/native-slint/README.md)、[egui](../apps/native-egui/README.md)、[发布规则](distribution/release-policy.md)与[设计](../DESIGN.md)。所有新发布必须同时包含 Android、Windows x86/x64、Linux AppImage、macOS Intel/Apple Silicon 和 iOS ARM64 应用包。

[Alpha.1](distribution/0.1.2-alpha.1.md) 已提供完整包集合，包括供 Sideloadly/AltStore 自行签名的过渡 iOS IPA。三项 iOS 模拟器测试通过；egui iOS 适配、发布者签名和真机安装仍待完成。Android 包已改用 FileInfra 证书，此前 Debug 签名安装需备份后卸载，卸载会删除应用私有数据。

两个原生分支均实现状态菜单。Alpha.1 关闭窗口可选择询问、后台或退出，并可记住选择；工具栏没有独立后台按钮。Intel egui 托盘启停和隔离目录传输通过，Linux StatusNotifier 宿主及物理 Windows/macOS ARM64 验收仍需完成。
