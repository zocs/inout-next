# inout

独立实现的 Rust HTTP 文件服务、静态 Vite + React 文件管理页面和可独立构建的 Slint 原生桌面试验。现有 Tauri 桌面/Android 安装包保留为过渡预览。桌面端选择共享目录，Android 前台预览版使用应用私有存储，其他设备通过浏览器上传、下载和管理文件。品牌配置、存储提供者、功能模块和原生生命周期分开设计，便于替换名称或扩展平台。应用显示名为 **inout**，仓库及分发 slug 保留 **inout-next**。

最终应用采用 Rust 原生绘制的 GUI。Vite 现在构建 React HTTP 浏览器文件管理器，保留组件、预渲染启动画面与文件服务契约。**先验证 Slint，不合适再切换 egui**；平台、无障碍、分发许可及实际性能是采用条件。当前桌面试验已直接控制真实 Rust 服务，不嵌入 WebView。[原生 GUI 评估](docs/native-gui_zh.md)区分功能试验、初测和正式选型，目前尚未发布替代原生应用。

目前是实验性 **0.1.0 preview**。可下载[桌面 preview.1](https://github.com/zocs/inout-next/releases/tag/v0.1.0-preview.1) 或 [Android arm64 preview.2](https://github.com/zocs/inout-next/releases/tag/v0.1.0-preview.2)，使用说明分别见[桌面预览指南](docs/distribution/preview.md)和 [Android 预览指南](docs/distribution/android-preview.md)。[CI](https://github.com/zocs/inout-next/actions) 在同一串行队列中覆盖 Linux x64、Android arm64 打包、Windows x86/x64 和 macOS ARM64/x64。Android 运行检查使用 API 36、4 KiB 页面、x86_64 模拟器；arm64 实机、16 KiB 实际运行及两台设备 Wi-Fi 传输尚未验证。安装、离线运行和商店验收分别记录，具体见[平台状态](docs/platforms.md)。iOS 适配安排在后续。尚无稳定正式版本。

- [English README](README.md)
- [需求](docs/requirements.md) · [路线图](ROADMAP.md) · [平台状态](docs/platforms.md)
- [架构](docs/architecture.md) · [API v1](contracts/api-v1.md) · [模块](docs/modules.md)
- [品牌与身份](docs/branding.md) · [设计系统](DESIGN.md) · [包体积与运行依赖](docs/distribution/size-and-runtime.md)
- [分享地址与二维码](docs/network-selection.md)
- [原生 GUI 选型与性能验收](docs/native-gui_zh.md)
- [应用商店前期准备](docs/distribution/store-readiness.md) · [隐私数据清单](docs/distribution/privacy-data-inventory.md)
- [签名复用与应用身份](docs/distribution/signing.md)

## 启动文件服务

构建固定使用 Rust 1.99.1、Node 26.13.1，网页锁定 Vite 8.4.1、React 插件 6.3.1 和 React 19.3.1；Python 脚本用于配置生成、打包和验证。运行已打包的 CLI 文件服务及静态网页不需要 Node 或 Python。

```sh
npm ci --prefix apps/web
npm --prefix apps/web run build
cargo run -p share-cli --locked -- \
  --root /path/to/shared-folder --web-dir apps/web/out \
  --listen 127.0.0.1:5000
```

把 `/path/to/shared-folder` 换成已有目录，再打开 `http://127.0.0.1:5000`。共享目录必须与网页资源目录分开。默认只读，Ctrl-C 停止服务。

网页构建保留 `apps/web/out/index.html` 和 `_next/` 资源目录，供 CLI、原生内嵌网页及 Android 流程使用。开发运行 `npm --prefix apps/web run dev`，地址为 `http://localhost:3100`。React 在构建时预渲染初始页面，浏览器复用同一组件树完成 hydration；生产请求只由 Rust 服务处理。[网页构建测量](docs/distribution/size-and-runtime.md#local-vite-browser-build)分别记录各检查点的导出体积与验证范围、历史 CI／发布包及目标验收。

添加 `--writable` 可明确启用上传、创建目录及存储提供者支持的重命名、移动、复制，无须强制设置访问密码。不设置密码时，已发布文件的删除权限保持关闭。如果需要保护全部文件访问并启用删除，在共享目录外生成密钥文件，将其中的访问密码填入浏览器：

```sh
python3 scripts/create_key.py ./access.key
cargo run -p share-cli --locked -- \
  --root /path/to/shared-folder --web-dir apps/web/out \
  --listen 0.0.0.0:5000 --writable --key-file ./access.key
```

其他设备使用共享电脑的局域网地址访问。配置密钥后，文件 API 都需要验证；HTTP 本身不加密密钥和文件内容。`--modules files` 会关闭上传和管理路由，更多参数见 `share-server --help`。

当前源码支持英语、简体中文、繁体中文、跟随系统语言及四种本地主题。切换语言或主题保留文件操作与传输状态。这些功能及可不设密钥的写入策略属于尚未发布的源码更新；现有 preview 下载包保留原先行为。

文件管理操作失败后，保留的控件先恢复可用状态，再归还该任务拥有的键盘焦点；用户主动选择的外部焦点，以及成功后表单消失时的焦点交接仍保持原契约。

浏览器先校验成功 JSON 响应中必需的状态、上下文、列表和条目结果字段，再使用这些数据；格式无效时显示本地化恢复操作，同时兼容新增字段及旧版本省略的可选能力标志。创建、管理操作及上传回执必须对应请求的精确目标路径与末级名称。上传回执必须说明文件类型，已知大小须与所选文件一致；未知大小仍保持兼容。回执无效时保留恢复／失败状态，即使服务端已执行操作；重试前先刷新并检查目标。

列表返回其他文件夹或不匹配的子路径时，页面显示“重试文件夹”，不提供对应文件操作。

传输初始化出错时，该上传标记为失败，后续排队文件仍能继续。取消尚未开始的上传会立即将其移出待传队列。已完成或已取消的记录仍保留所选 File 引用，直到“清除已完成”移除记录；即使前一任务仍在等待，清除已取消的排队记录也能释放其引用。

长文件页面滚动后会显示 TOP，点击后回到页面顶部，焦点移到当前文件夹标题。启用“减少动态效果”时立即滚动；选中项目、草稿和上传保留。左侧的文件位置与权限提示分为独立段落。

浏览器顶部明确标注“当前权限”。允许下载时，选择文件可预览：文本最多读取 256 KiB，超过 32 MiB 的图片需主动加载，音视频使用浏览器支持的编解码器。HTML、SVG、PDF 和未知格式仍作为附件下载。刷新会重新读取选中文件，即使大小和修改时间没有改变。独立重命名或删除权限也能选择目录；旧管理请求返回后不会清掉后来选择的条目或新目录草稿。

空文件夹按当前权限提示“可以上传文件”“可以新建文件夹”或两者，繁体中文采用相应自然表述。这次文字调整通过51项相关 Chromium 回归及36种真实服务的语言、权限和窗口组合检查，保留现有文件操作流程与原生布局。

公共网页与脚本现在按请求协商缓存的 gzip 表示，并使用内容 ETag 进行浏览器重验证。HEAD 返回所选 GET 表示的元数据，匹配 If-None-Match 时返回空的 304。此前 36 文件 Next 导出的本地检查显示，首选资源传输字节减少 69.1%，[分发测量](docs/distribution/size-and-runtime.md#local-public-resource-delivery)保留该范围，并与新 Vite 导出分开。用户文件下载和内联预览继续使用经过认证的、未压缩的 Range 路径。

## 试用原生桌面应用

权限预设的焦点边框完整绘制在选中行内部，下一行不会遮住下沿。最新修正通过67项 GUI/33项无渲染器测试、严格检查及六种固定工具链桌面编译。鼠标与键盘边框检查使用生产 AppWindow 测试后端；实际字体、设备和渲染器仍需单独验收。

完成上面的网页导出，并安装目标系统的图形和字体构建依赖，然后执行：

```sh
cargo run --manifest-path apps/native-slint/Cargo.toml --locked
```

通过路径输入框旁的系统选择器、以 `~` 开头的路径或路径/选择器上方、与“文件夹”标签同一行的“常用文件夹”展开项选择文件夹。权限预设为“查看和下载”“允许上传”“允许管理文件”，当前选项显示完整说明。密码输入框内提示“允许留空”；删除需要设置密码并通过认证。“开始分享”或“停止分享”占满设置栏宽度，位于文件夹、密码和权限预设之后。独立“权限”和网络/端口详情放在按钮后；展开“权限”后，可分别调整上传、管理、重命名和删除，自定义组合不必匹配预设。标准桌面流程及运行中的地址、复制/打开操作在已测窗口初始视口内可见，无需手动滚动；展开详情、诊断和特别长的名称仍可滚动。成功开始分享后，连接区域显示真实地址及只包含 URL 的二维码；地址下方一行放置复制和在浏览器中打开。Linux/Android 优先显示已识别的 Wi-Fi/有线连接，虚拟连接靠后，回环地址最后。

分享期间修改权限后，点击“应用权限”。新请求使用已应用的权限，正在进行的传输保留原权限。更换文件夹、访问密码、网络设置或端口前，需先停止分享。接收端浏览器要重新加载页面，才会更新可见操作。停止或关闭正在分享的应用需要确认；“继续分享”保留监听和已接纳的传输。本轮记录在停止后保留，下一次成功开始分享时重置。“已保存”表示文件已在分享设备上保存；“已发送”不代表接收设备已保存。

原生试验支持英语、简体中文和繁体中文，四种强调色，以及系统/浅色/深色外观。中性明暗背景搭配绿、橙、蓝或紫色强调色，保留点阵字标；成功开始分享时，连接内容只淡入一次，时长 180 毫秒。控件立即可用，语言、主题和进度变化不会重播。`INOUT_NATIVE_REDUCE_MOTION=1` 关闭动态效果。语言、外观及设置草稿（包括显式权限开关）会在修改呈现选项、启动、成功应用权限和普通关闭时保存到当前用户的应用配置目录。旧偏好文件从预设推导默认值，有效显式开关分别覆盖对应值。访问密码和运行策略版本不保存；新窗口没有密码时会清除删除权限。停止后密码草稿仍在当前窗口内存中，普通关闭会丢弃它。`INOUT_NATIVE_PREFERENCES` 可指定另一文件，空值关闭保存。系统动态效果检测、网络变化订阅、热点识别、持久历史和续传、单任务取消及实时密码修改仍待实现。

五秒内激活应用名称按钮五次，可打开页面内的临时诊断；也可用键盘操作。下载缓冲区可设为 16–128 KiB，每次递增 16 KiB，默认 128 KiB。只读测试可选择 1/2/4/8 个连接，路径需相对于分享文件夹，最多 4,096 个 UTF-8 字节；文件须非空，且每个连接至少分到一个字节。测试在分享设备上读取文件开头最多 64 MiB，总时限 30 秒。面板分别显示当前缓冲区、待应用的选项和上次测试使用的设置。缓冲区更改只影响新下载。测试期间可以取消或关闭诊断，也可停止分享或调整权限。关闭诊断或确认停止分享后，会取消并等待测试清理，恢复默认设置并清除结果；选择“继续分享”会保留测试。路径、设置和结果不保存。结果仅反映本机读取吞吐量，不能证明另一台设备的网络速度或文件完整性。HTTP 文件管理页面没有诊断权限。

当前源码阻止口令字段通过复制、剪切及 PRIMARY 选区导出文本，点击“显示”后仍保留保护，同时保留选区编辑、粘贴和组合输入。新的 Linux X11 检查已验证剪贴板原值、剪切或替换粘贴后的真实认证、普通地址复制，以及目录和口令字段的 Rime 输入。“显示”会呈现口令，已测试的无障碍接口也能读取显示文本。完整读屏、更多字体/输入法及 Windows/macOS/Wayland 输入行为仍是采用前关卡，具体见[原生验证范围](docs/native-gui_zh.md)。

GUI release 构建必须先完成静态网页导出，网页会编译进程序。新原生 ZIP 不需要旁置 `web/`，可分享包含程序本身的目录。debug 和无渲染器构建允许缺少导出并保留开发资源回退；原生窗口仍不使用 WebView。

优化版 ZIP 打包、系统依赖及独立的 MIT/框架许可说明见[原生试验指南](apps/native-slint/README.md)。运行包不需要构建工具；原生试验不代表安装、旧系统、移动端或商店验收完成。

Windows 源码保留 FemtoVG 优先，并在 OpenGL 初始化失败时使用软件渲染后备。此前 x86/x64 试验通过 Windows10x64 实际启动、语言读回、中文目录及原上传连接跨呈现切换/取消停止的检查；这些结果早于当前自绘控件改版。[Windows 验证范围](docs/native-gui_zh.md#windows-默认渲染器与输入)分别记录旧检查点与改版控件、真正32位系统、输入法/读屏、安装及离线体验和显示帧等待验证关卡。

[d42048d 的较早 Slint 试验 CI 产物](https://github.com/zocs/inout-next/actions/runs/44239092778)提供 Linux x64、Windows x86/x64 和 macOS ARM64/x64 ZIP，包含 Windows 后备和写值修复。这些包早于内嵌网页、二维码和自绘控件改版，仍需保留旁置的 `web/`。Windows x86/x64 ZIP 为 6.95/6.99 MiB，包内精确程序通过启动、简繁英切换、主题保留和正常关闭回归；它们与已发布预览分开。[包体积测量](docs/distribution/size-and-runtime.md#windows-fallback-and-input-ci-packages)保留这一历史检查点及其运行依赖。

## 过渡 Tauri 宿主

安装所在平台的 Tauri 构建依赖，然后执行：

```sh
npm ci --prefix apps/desktop
npm --prefix apps/desktop run dev
```

桌面宿主通过系统对话框选择目录，设置仅本机或局域网访问、上传和管理权限、访问密码，再启动服务并打开文件管理窗口。原生宿主控件只在既有 Tauri 内部／开发来源加载独立本地脚本，普通 HTTP 管理页加载自己的脚本。宿主脚本加载失败会结束启动画面并显示本地化“重试”，重新加载页面再尝试。页面重载后显示实际运行设置，状态接口不会返回访问密码。被动状态读取成功后只清除其连接错误，保留并优先显示其他操作错误。定时和窗口聚焦触发的被动刷新共用一个在途状态请求，启动／停止仍可使用，并使旧回复失效。关闭文件管理窗口会停止共享。

Rust 服务库已支持运行期间原子更新权限和密钥，并提供有界传输记录。已接纳的任务保留开始时的权限快照。Slint 现在可在分享期间应用独立权限，保留口令和监听。此处的过渡 Tauri 宿主仍在停止共享后修改访问设置；Tauri 实时控件及认证状态切换时浏览器传输任务的完整所有权处理仍待实现。

保留可复用的点阵字标，随产品配置更名。启动呈现使用轻量过渡，跟随实际就绪状态结束，没有强制等待，并尊重系统“减少动态效果”设置。清理时间读取实际 CSS 过渡时长和延迟，上限一秒；退出动画期间，已就绪的控件始终可以操作。

在原生宿主内，五秒内激活应用名称按钮五次可打开临时诊断面板；键盘操作同样可用。面板脚本加载中或不可用时，显示本地化状态／错误与“关闭诊断”，宿主仍可操作；关闭后焦点返回名称按钮，迟到的加载结果不会重新打开面板。诊断只在面板挂载后启用。下载缓冲可在 16–128 KiB 间按 16 KiB 调整，默认 128 KiB，只影响后续下载。面板可对相对共享文件路径进行一次只读本机回环测速，选择 1/2/4/8 个连接，最多读取文件前 64 MiB，整体超时 30 秒；测试文件必须非空，且每个连接至少分到一个字节。被动诊断状态轮询共用一个在途请求，保留应用设置／运行测试／停止／关闭操作，并丢弃已被新操作淘汰的回复。可取消测试，关闭诊断或停止共享会恢复默认值。结果反映共享设备上的本机采样，不能代表另一台设备的网络速度；HTTP 文件管理窗口没有原生诊断权限。

Linux 原生生产编译：

```sh
npm --prefix apps/desktop run tauri -- build --no-bundle -- --locked
```

## Android 前台预览版

Android 宿主将应用自己的存储共享给另一台设备的浏览器。启用上传/管理，生成访问密码，再启动共享并使用页面显示的局域网地址。上传文件在停止、重启及 Activity 重建后保留；清除应用数据或卸载会删除文件。当前没有任意目录选择、文件导入界面或本机文件管理窗口。

共享时保持应用在屏幕上。Home 或系统返回键会停止共享并取消未完成传输；回到应用后需手动重新启动。原生前台 Service、SAF 目录授权和通知控制仍是后续任务。预览版使用独立的 `io.github.zocs.inoutnext.preview` 包名与保留的预览证书，与 FileInfra 及未来正式应用分别安装。构建、安装和测试边界见 [Android 指南](docs/distribution/android-preview.md)。

## 验证与打包

```sh
python3 scripts/sync_product.py --check
python3 -m unittest discover -s tests -v
npm --prefix apps/web run typecheck
npm --prefix apps/web run test:build
npm --prefix apps/web run build
cargo fmt --all -- --check
cargo fmt --manifest-path apps/desktop/src-tauri/Cargo.toml -- --check
cargo fmt --manifest-path apps/native-slint/Cargo.toml -- --check
cargo test --workspace --locked
cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked
cargo test --manifest-path apps/native-slint/Cargo.toml --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo clippy --manifest-path apps/desktop/src-tauri/Cargo.toml --all-targets --locked -- -D warnings
cargo clippy --manifest-path apps/native-slint/Cargo.toml --all-targets --locked -- -D warnings
cargo build -p share-cli --locked
npm --prefix apps/web run test:e2e
python3 scripts/verify_runtime.py --mib 128
```

新的同一提供者上传／父目录协调通过 130 项工作区测试、格式及严格 all-target Clippy，以及六次实际 CLI/TCP HTTP 请求，覆盖冲突、同级目录移动、上传／下载完整性及上传完成后的修改。这些 Linux 检查与原生、Android、目标设备和 CI 验收分开。

此前上传收据检查点使用真实 Rust TCP 服务及文件系统通过全部 175 项 Chromium 用例，跳过、非预期和不稳定结果均为零；[检查点测量](docs/distribution/size-and-runtime.md#local-vite-browser-build)与[平台说明](docs/platforms.md)将这项功能集成与原生／设备、打包及 CI 验收分开。

`236907a` 浏览器/过渡宿主文字检查点统一使用“访问密码”/“存取密碼”，连接状态显示“正在连接应用”，诊断结果标为“本机读取吞吐量”。“已保存”表示共享设备已确认保存文件，并不表示收到确认后才开始写盘。类型检查、构建、一项构建测试及 90 项相关 Chromium 用例通过，跳过、非预期和不稳定结果均为零；另有独立布局检查覆盖简繁中文和 320/390/1440 像素宽度。使用未改动的 `601bf39` 原生源码重新构建了 Linux 调试程序，核对六份最新内嵌资源后在本地重新启动；这不增加完整原生测试重跑、新目标/设备或优化版包验收。

`4a94508` TOP/左侧提示检查点通过类型检查、构建、一项构建测试、五项重点回归及全部180项 Chromium 集成用例，跳过、非预期和不稳定结果均为零。该检查点的原生可读性源码通过63项 GUI/33项无渲染器测试、两种配置各自的8进程×32轮偏好检查、严格 Clippy/构建/格式及 Linux GUI/无渲染器、Windows MSVC x86/x64、macOS Intel/ARM64 固定工具链编译。对应 Linux 调试程序核对六份网页资源，并在本地 Wayland 桌面显示；这不代表实际输入、目标安装/设备或显示帧验收。[原生范围](docs/native-gui_zh.md#slint-桌面功能试验)与[网页测量](docs/distribution/size-and-runtime.md#local-vite-browser-build)分别记录。

`362f8ef` 桌面布局检查点通过66项 GUI/33项无渲染器测试、两种配置各自的8进程×32轮偏好检查、严格 Clippy、GUI 开发构建和格式检查，以及同样六种配置的 Linux 固定 Rust 1.99.1 原生编译。24项生产 AppWindow 测试覆盖780×600、1000×780、817×993，三种语言和八种主题，并检查全部预设/密码组合。分享操作位于实际输入和当前预设说明之后，开始按钮与地址、复制/打开无需手动滚动；1000×780下五项实际权限均可见。这些是测试后端几何/输入检查，与实际字体、目标设备及显示帧分开。已核对的调试程序内嵌全部六份未变网页资源，并在本地 Wayland 桌面显示；这仅验证可启动，不增加实际输入/字体或目标安装/设备验收。180项浏览器结果保留此前检查点范围。

浏览器测试使用真实 Rust 服务和文件系统，原生命令边界模拟与实际设备测试分别记录。可在 `apps/web` 中运行 `npx playwright install --with-deps chromium` 安装测试浏览器，或通过 `PLAYWRIGHT_CHROMIUM_EXECUTABLE` 指定已有 Chromium。

最新的 [da7a770 CI](https://github.com/zocs/inout-next/actions/runs/45864654594) 通过 Linux、Android、Windows x86/x64 和 macOS x64。两个 Windows 目标均通过原有线程及独立进程偏好保存回归、严格 Clippy、构建、包检查，以及包内 Slint 程序的启动、语言、主题和正常关闭检查。macOS arm64 因托管 runner 容量不足，在获得执行机器前被取消，因此整轮结果仍为失败，完整六目标验收尚未完成。这些产物早于当前剪贴板修正。[平台状态](docs/platforms.md#ci)记录各目标的实际验证范围。

包含剪贴板修正的源码已通过本地 Rust 1.99.1 全目标编译检查：Linux 有／无 GUI、Windows MSVC x86/x64、macOS Intel/ARM64，以及独立 Linux 优化构建。这些检查会编译回归目标，但不执行测试。[新的本地 Linux ZIP](docs/distribution/size-and-runtime.md#local-native-clipboard-correction)包含已通过 X11 验证的同一 Rust 1.100.0 程序；编译器兼容、包内容检查和目标运行结果各自保留实际范围。

此前 `bd37e8c` 实时权限检查点在 Linux 固定 Rust 1.99.1 下通过41项宿主测试；本地 Rust 1.100.1 通过8项重点宿主 TCP 用例、35项 GUI/26项无渲染器原生测试，两种配置各自的8进程×32轮偏好检查、严格Clippy及开发构建。固定1.99.1 通过五个原生桌面目标及 Linux 无渲染器/CLI/Tauri 消费者的 all-target 编译。7项生产 AppWindow 测试后端交互及真实 TCP 上传延续检查保留[独立验证范围](docs/native-gui_zh.md#slint-桌面功能试验)，本次没有重跑浏览器或增加原生包、CI、目标设备验收。

此前 `601bf39` 诊断/布局检查点在 Linux Rust 1.100.1 和固定1.99.1 下分别通过52项宿主测试；本地 Rust 1.100.1 通过60项 GUI/33项无渲染器原生测试，两种配置各自的8进程×32轮偏好检查、严格 Clippy、开发构建及相关格式检查。18项生产 AppWindow 测试后端用例，与真实文件服务/受控 TCP 用例分别记录[验证范围](docs/native-gui_zh.md#slint-桌面功能试验)，不增加浏览器重跑、优化版包、目标设备或显示帧验收。固定 Rust 1.99.1 另通过 Linux GUI/无渲染器、Windows MSVC x86/x64、macOS Intel/ARM64 原生 all-target 编译、四个外部目标的宿主编译及 Linux Tauri 消费者编译。外部目标测试只编译，不执行。

Android 扩展增加了真实资源/索引、Kotlin 文件系统、私有宿主和前台生命周期检查。实际 release APK 已用于认证 HTTP 操作、浏览器上传/下载、监听关闭、重启文件保留及 Activity 生命周期测试；模拟器结果与真机、商店验收分别记录。此前使用完整文件校验的核心对比测量了 128 KiB 缓冲及原句柄 Range 定位，并与旧引擎、FileInfra 实际发布的 dufs 对照。[体积与运行报告](docs/distribution/size-and-runtime.md) 同时记录下载耗时、多连接峰值内存和本机缓存采样边界；这些结果尚不能代表 GUI 或物理局域网性能。

[桌面检查点 c004d68](https://github.com/zocs/inout-next/actions/runs/43649949553) 已按顺序通过全部五个目标。下载后的五份 CLI ZIP、六份原生包已核对程序架构及本轮测试的全部 35 个网页资源，Debian 包与 Windows 安装器的生成身份检查也已通过。产物验证与安装、真机、离线运行及签名验收分别记录。

[CI 工作流](.github/workflows/ci.yml) 使用仓库级单队列：Linux 验证、Android arm64、Windows x86/x64，最后 macOS arm64/x64；矩阵均设置 `max-parallel: 1`。各桌面目标分别测试、检查和构建 Slint，并在 CLI 与过渡 Tauri 产物旁提供独立原生 ZIP。Android 继续构建 Tauri 前台组合，复用 Linux 已测网页导出，验证 Cargo 子进程锁文件、优化后的未签名 APK、manifest、资源、ABI、ELF 和原生 ZIP 对齐；直接预览签名在产物验收后单独进行。macOS 只编译一次，随后仅对 `hdiutil create` 的资源繁忙错误最多尝试三次打包；其他错误立即失败。Windows 离线便携版和旧 Linux 兼容版仍有独立里程碑。

[d42048d 的 CI 44239092778](https://github.com/zocs/inout-next/actions/runs/44239092778)六项任务全部成功，实际运行区间没有重叠。各桌面目标通过 15 项 Tauri 组合及 14 项 Slint 测试；核心测试分别为 Linux 88 项、Windows 各 80 项、macOS 各 86 项。Linux 另通过 56 项工具、131 项浏览器用例及 128 MiB 流式、8 MiB 移动目录运行检查。Android 通过七项 Kotlin 用例和两个锁定依赖的 arm64 编译子进程。已核对九份下载产物的校验值；五份 Slint ZIP、五份 CLI ZIP、六份过渡桌面包和未签名 Tauri APK，均匹配本轮精确的 36 文件 / 1,084,607 字节网页导出。Windows 回归使用包内精确的 Slint 程序，不启动分享。macOS GUI 实际运行、安装与离线行为、签名、商店及正式选型仍分别验收。

Android preview.2 来自 [4dd4b51 的 CI 43704226914](https://github.com/zocs/inout-next/actions/runs/43704226914)，六个目标全部串行通过。签名后的 arm64 APK 为 15.39MiB；[安装指南](docs/distribution/android-preview.md) 记录精确字节、校验值、各桌面目标32项原生测试、53工具/91浏览器/7Kotlin测试，以及单独的模拟器运行证据。

较早的多语言与实时权限核心检查点已通过 [abeabd1 的 CI 43744797175](https://github.com/zocs/inout-next/actions/runs/43744797175)，六个目标全部串行成功。各桌面目标通过33项 Tauri 宿主测试，Linux另通过53项工具和131项浏览器测试；Android通过七项Kotlin测试、锁定依赖的arm64实际编译及APK检查。五份服务端ZIP、六份桌面包和未签名APK均与该轮已测试的36个网页资源一致。该 CI 早于宿主抽取和 Slint 试验，不能作为新原生源码的 CI 验收。[平台状态](docs/platforms.md)记录核心测试数量与尚未完成的设备验收，[体积报告](docs/distribution/size-and-runtime.md)分别记录各检查点和已发布预览的测量。

较早的 Slint 本地集成通过 88 项核心/宿主、15 项 Tauri、14 项 Slint、56 项工具及 131 项浏览器测试，以及严格 Clippy 和格式检查。其 Linux 交互覆盖移出源码目录后的传输哈希、系统选择器、地址复制、浏览器访问及暂停上传期间的确认/清理；可执行文件/ZIP 为 17.88/8.79 MiB，网页作为单独资源提供。[体积与运行报告](docs/distribution/size-and-runtime.md)保留这些历史测量，与当前内嵌改版、CI 和发布产物分开。

```sh
cargo build -p share-cli --release --locked
python3 scripts/package_portable.py --binary target/release/share-server \
  --target linux-x64 --output .local/packages
```

CLI release 使用根工作区配置剥离符号，保留 Cargo 默认的 panic 展开行为，并移除 HTTP 库未使用的中间件依赖。加入 gzip 前的 Linux x64 对照中，程序从 3.89 降到 2.77 MiB；新增 gzip/ETag 后的程序为 2.85 MiB。[测量与运行检查](docs/distribution/size-and-runtime.md#local-public-resource-delivery)和现有 CI 包分别记录。需要带符号的错误回溯时使用未剥离或 debug 构建。

ZIP 包含固定名称的服务程序、构建好的 `web/`、产品配置、许可证、`THIRD_PARTY.md`、`LICENSES/public-assets.md` 和运行说明。分发应用时保留这些声明。运行 CLI ZIP 与运行 Tauri 桌面包的依赖不同。

## 从初期准备应用商店

[商店调研](docs/distribution/store-readiness.md) 按 2026-11-14 的官方要求分别记录 Google Play、F-Droid、iOS/iPadOS 和 Mac App Store。Android 需要当前 API 36 提交目标、16 KB 实际运行、SAF 目录授权、正确的前台服务，以及真实 F-Droid 源码构建 recipe；前台 APK 预览并不代表通过这些关卡。Apple 需要分别实现 iOS 前台共享和 Mac App Store 沙盒、签名及隐私要求。稳定应用身份、独立构建号、签名延续、第三方许可及真实的数据/传输安全披露都纳入早期设计。iOS 产物与商店审核仍未完成。

## 当前范围

新项目没有 dufs 依赖、复制的服务端或 sidecar；文件操作由 Rust 实现，Vite 只导出静态 React 网页。模块使用明确接口和配置注册，尚未实现动态第三方插件 ABI。修改 `product.json` 后同步和重建即可更换网页、窗口显示名称及便携包文件名；`config/native-identity.json` 单独保存关联的应用 ID、稳定安装名和 WiX 升级 UUID。显示改名时，系统安装名保持稳定；更换安装身份需要明确迁移和平台升级验证。

上传默认上限 2 GiB，支持连续流式传输，尚无断点续传和崩溃恢复。同一 FsStore 文件系统提供者内，活跃上传会保留父目录链的身份；这些目录的重命名、移动或删除返回忙碌冲突，直到上传完成或取消清理结束。读取和无关同级目录移动仍可使用；其他提供者实例、进程及外部文件系统修改不属于这项协调范围。目录复制未实现。Windows 的文件及目录移动、重命名暂时关闭，上传和复制需要支持硬链接的文件系统；Linux/Android/Apple 使用原生排他重命名。服务端拒绝根目录修改、路径越界、符号链接分享和隐式覆盖。

传输完成或取消后，磁盘上保留空的内部 `INOUTTMP` 目录，避免并发上传竞争临时目录清理。公共列表隐藏该目录，取消操作仍会移除未发布文件；进程或系统崩溃后的恢复仍待实现。

文件系统列表读取、上传准备、写入和持久化刷盘已移出异步工作线程。取消会等待归属该操作的磁盘任务及未发布暂存文件清理，较慢的内核调用仍可能延迟停止。其他文件元数据和修改操作仍同步执行。[存储 I/O 验证](docs/distribution/size-and-runtime.md#local-storage-io) 单独记录本机双工作线程和 CLI 的范围，原生界面及目标设备仍需各自验收。

不可变网页 bundle 的原文与保留的 gzip 内容合计不超过 128 MiB，最多 10,000 个文件、128 层目录；元数据和临时压缩分配不属于这个内容预算。目录资源拒绝根重叠、符号链接、共享内容硬链接及 Linux bind mount 别名。Linux/Android 通过有界挂载来源检查，让普通单链接资源不必扫描整个共享目录；硬链接或无法读取拓扑时保留最多 100,000 条目的身份扫描。两个子树之外的合法 `nsfs` 命名空间句柄挂载不会迫使扫描，任一子树内的这类不透明来源挂载仍被拒绝。跨设备身份的叠层文件系统无法证明底层隔离，直接拒绝；其他平台保留原有扫描。原生内嵌 bundle 不打开资源目录。目录资源过大或无法证明隔离时拒绝启动，CLI 可省略 `--web-dir` 仅提供 API。用户文件的 ETag/If-Range、持久续传及 HTTPS 代理来源策略仍是后续任务。
