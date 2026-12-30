# 原生 GUI 评估

Android、Windows、Linux 和 macOS 是最低支持范围。egui macOS x64/arm64 包补齐桌面编译范围，但 Android 的授权存储、生命周期、输入和应用集成仍未完成，不能声明四平台达标。Intel macOS 窗口启动已验证，ARM64 执行和真机输入/无障碍仍为独立门槛。

[egui/eframe 对照](distribution/0.1.2-preview.3.md) 已实现复用同一宿主服务的 Fluent 桌面核心原型，包含目录、权限、二维码和中断确认。当前使用 Glow、英文和本轮设置，与更广泛的 Slint 试验范围不同；两者尚未正式采用，也没有同条件性能胜出结论。

[0.1.1 正式版](distribution/0.1.1.md)保留 Tauri 作为过渡桌面/移动端宿主，Vite + React 提供静态 HTTP 管理页面。Slint 是第一评估，egui/eframe 纳入 Fluent 桌面主动对照；正式包尚未采用替代绘制器。[Preview.2](distribution/0.1.2-preview.2.md) 提供无需 WebView2 的轻量 Windows x86/x64 和 Ubuntu 18.04 AppImage 原生试验包。

## Slint 桌面试验

试验直接控制独立 share-host Rust 服务，不嵌入 WebView，提供原生语言/主题、文件夹选择与常用位置、有标签的地址和仅包含 URL 的二维码、独立权限草稿/实时应用、本轮回执、诊断与中断确认。两线程 Tokio 桥限制命令并合并被动进度，保留完成事件身份。

GUI 发布构建要求内嵌同一份静态网页导出。偏好不保存密钥或实时权限修订号。密钥剪贴板保护覆盖隐藏/显示状态的复制、剪切和 PRIMARY，同时保留普通选择、粘贴与输入组合。Windows 在缺少 OpenGL 时提供软件绘制回退。

本次 Linux 锁定依赖测试与严格 Clippy 覆盖真实 TCP/存储行为和生产 AppWindow 测试后端的几何/输入。它们不等于真机字体、显示帧、辅助输入、安装或设备性能。历史五目标 CI 与 Windows 试验包保留原检查点范围。

## 正式采用门槛

- 桌面：Linux/macOS/Windows 的构建、实际启动/输入、安装升级及运行库。
- Windows32：真实32位系统、软件绘制、键盘/输入法/无障碍及包运行。
- Android：明确最低 API 与工具链、授权/存储适配、中文输入/TalkBack、真机 ARM64/16KiB、生命周期与能耗。
- iOS/iPadOS：原生宿主、安全范围文档、前台中断、中文输入/VoiceOver、签名真机和商店要求。
- 无障碍：实际读屏、键盘、焦点、对比度与减少动态效果。
- 分发：依赖/SDK 许可、声明、渠道身份/签名和可重复打包。
- 性能：同条件目标设备上的实际显示帧、输入延迟、空闲/RSS、资源/迁移包及能耗。

以同一目录选择、启停、地址/二维码和权限流程主动比较 egui/eframe 与 Slint 的体积、离线依赖、交互和绘制兼容性；不必等 Slint 失败才尝试 egui。未验证的平台属于待办，不代表失败；Iced 保留为比较选项。Tauri 的 API24 目标不等于 Slint Android 的最低系统验收。

## Windows 绘制与输入

保留软件回退、语言/主题值操作和密钥输入隐私。固定测试后端与历史 Windows 运行结果，不能替代实际选择/输入法/辅助输入、真实32位安装/离线运行或当前显示帧验收。

## 构建与验证

先构建网页导出，再使用 apps/native-slint/Cargo.toml 执行 cargo test/build。无绘制器构建使用 --no-default-features，GUI 使用默认 gui 特性。内嵌资源及最终包必须匹配同一导出。

[试验 README](../apps/native-slint/README.md)、[第三方声明](../apps/native-slint/THIRD_PARTY.md)及保留的 Slint 许可约束其打包，不更改稳定 Tauri 安装身份。参见[平台](platforms.md)、[技术方向](../ROADMAP.md#technology-direction)、[架构](architecture.md)和[设计](../DESIGN.md)。完整比较、审阅和验证记录保留在本地。

## 其他 Rust 候选

保持 Slint 优先、egui 主动对照。可比较 iced（桌面状态/消息架构）、GPUI（GPU 桌面
工具包）、Floem（响应式桌面视图）、Freya（Skia 与组件模型）、Relm4（GTK4，
更适合 Linux）。这些框架尚未在本项目完成平台、输入、可访问性和发行验证，
不能仅因界面观感问题直接宣布替换。详见[候选与边界](native-gui.md#additional-rust-candidates)。
