#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Locale {
    English,
    Simplified,
    Traditional,
}

impl Locale {
    pub fn from_tag(tag: &str) -> Option<Self> {
        let normalized = tag.trim().split(['.', '@']).next()?.replace('_', "-");
        let parts: Vec<_> = normalized.split('-').collect();
        let language = parts.first()?;
        if parts
            .iter()
            .any(|part| part.is_empty() || !part.bytes().all(|byte| byte.is_ascii_alphanumeric()))
        {
            return None;
        }
        if !language.eq_ignore_ascii_case("en") && !language.eq_ignore_ascii_case("zh") {
            return None;
        }
        let mut script = None;
        let mut region = None;
        let mut extlangs = 0;
        for (index, part) in parts.iter().enumerate().skip(1) {
            if part.len() == 1 {
                if !valid_extensions(&parts[index..]) {
                    return None;
                }
                break;
            }
            if part.len() == 4 && part.bytes().all(|byte| byte.is_ascii_alphabetic()) {
                if script.is_some() || region.is_some() {
                    return None;
                }
                script = Some(*part);
            } else if (part.len() == 2 && part.bytes().all(|byte| byte.is_ascii_alphabetic()))
                || (part.len() == 3 && part.bytes().all(|byte| byte.is_ascii_digit()))
            {
                if region.is_some() {
                    return None;
                }
                region = Some(*part);
            } else if part.len() == 3
                && part.bytes().all(|byte| byte.is_ascii_alphabetic())
                && script.is_none()
                && region.is_none()
                && extlangs < 3
            {
                extlangs += 1;
            } else if !((5..=8).contains(&part.len())
                || (part.len() == 4 && part.as_bytes()[0].is_ascii_digit()))
            {
                return None;
            }
        }
        if language.eq_ignore_ascii_case("en") {
            return Some(Self::English);
        }
        if script.is_some_and(|value| value.eq_ignore_ascii_case("Hans")) {
            return Some(Self::Simplified);
        }
        let traditional = script.is_some_and(|value| value.eq_ignore_ascii_case("Hant"))
            || region.is_some_and(|value| {
                ["TW", "HK", "MO"]
                    .iter()
                    .any(|region| value.eq_ignore_ascii_case(region))
            });
        Some(if traditional {
            Self::Traditional
        } else {
            Self::Simplified
        })
    }

    pub fn from_index(index: i32) -> Self {
        match index {
            1 => Self::Simplified,
            2 => Self::Traditional,
            _ => Self::English,
        }
    }

    pub fn index(self) -> i32 {
        match self {
            Self::English => 0,
            Self::Simplified => 1,
            Self::Traditional => 2,
        }
    }
}

fn valid_extensions(mut parts: &[&str]) -> bool {
    let mut seen = [false; 36];
    while let Some(singleton) = parts.first() {
        if singleton.len() != 1 {
            return false;
        }
        let token = singleton.as_bytes()[0].to_ascii_lowercase();
        parts = &parts[1..];
        if token == b'x' {
            return !parts.is_empty() && parts.iter().all(|part| (1..=8).contains(&part.len()));
        }
        let index = if token.is_ascii_digit() {
            usize::from(token - b'0')
        } else {
            usize::from(token - b'a') + 10
        };
        if std::mem::replace(&mut seen[index], true) {
            return false;
        }
        let count = parts.iter().take_while(|part| part.len() != 1).count();
        if count == 0
            || !parts[..count]
                .iter()
                .all(|part| (2..=8).contains(&part.len()))
        {
            return false;
        }
        parts = &parts[count..];
    }
    true
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidPort;

pub fn parse_port(input: &str) -> Result<u16, InvalidPort> {
    let input = input.trim();
    if input.is_empty() || !input.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(InvalidPort);
    }
    input.parse().map_err(|_| InvalidPort)
}

/// What other devices may do. Deleting additionally needs an access key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Access {
    ReadOnly,
    Upload,
    Manage,
}

impl Access {
    pub fn from_index(index: i32) -> Self {
        match index {
            1 => Self::Upload,
            2 => Self::Manage,
            _ => Self::ReadOnly,
        }
    }

    pub fn index(self) -> i32 {
        match self {
            Self::ReadOnly => 0,
            Self::Upload => 1,
            Self::Manage => 2,
        }
    }

    pub fn uploads(self) -> bool {
        self != Self::ReadOnly
    }

    pub fn manage(self) -> bool {
        self == Self::Manage
    }

    pub fn permissions(self, keyed: bool) -> share_host::SharingPermissions {
        share_host::SharingPermissions {
            upload: self.uploads(),
            manage: self.manage(),
            rename: self.manage(),
            delete: self.manage() && keyed,
        }
    }
}

/// A short size with binary multiples, as file managers show it.
pub fn format_bytes(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    if bytes < 1024 {
        return format!("{bytes} B");
    }
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    // Round half up at the displayed precision, then carry into the next unit.
    let mut shown = if value < 100.0 {
        (value * 10.0).round() / 10.0
    } else {
        value.round()
    };
    if shown >= 1024.0 && unit < UNITS.len() - 1 {
        shown /= 1024.0;
        unit += 1;
    }
    if shown < 100.0 {
        format!("{shown:.1} {}", UNITS[unit])
    } else {
        format!("{shown:.0} {}", UNITS[unit])
    }
}

macro_rules! catalog {
    ($($key:ident => ($english:literal, $simplified:literal, $traditional:literal)),+ $(,)?) => {
        #[derive(Clone, Copy)]
        pub enum TextKey { $($key),+ }
        pub fn text(locale: Locale, key: TextKey) -> &'static str {
            let values = match key { $(TextKey::$key => [$english, $simplified, $traditional]),+ };
            values[locale.index() as usize]
        }
    };
}

catalog! {
    ShareFolder => ("Share a folder", "分享文件夹", "分享資料夾"),
    Intro => ("Share this folder with devices on the same network.", "与同一网络中的设备分享这个文件夹。", "與同一網路中的裝置分享這個資料夾。"),
    Folder => ("Folder", "文件夹", "資料夾"),
    ChooseFolder => ("Choose folder", "选择文件夹", "選擇資料夾"),
    FolderHint => ("Choose the folder you want other devices to access.", "选择希望其他设备访问的文件夹。", "選擇希望其他裝置存取的資料夾。"),
    Start => ("Start sharing", "开始分享", "開始分享"),
    Stop => ("Stop sharing", "停止分享", "停止分享"),
    OpenBrowser => ("Open in browser", "在浏览器中打开", "在瀏覽器中開啟"),
    CopyAddress => ("Copy address", "复制地址", "複製位址"),
    Address => ("Share address", "分享地址", "分享位址"),
    NoAddress => ("Start sharing to show the address here.", "开始分享后，地址会显示在这里。", "開始分享後，位址會顯示在這裡。"),
    Key => ("Access key", "访问密码", "存取密碼"),
    KeyHint => ("Optional. Without a key, devices that can reach this address can open the folder. Deleting files requires a key.", "可选。不设置密码时，能访问此地址的设备都可以打开文件夹。删除文件需要密码。", "非必填。未設定密碼時，能連到此位址的裝置都可以開啟資料夾。刪除檔案需要密碼。"),
    Upload => ("Allow uploads", "允许上传", "允許上傳"),
    Manage => ("Allow file management", "允许管理文件", "允許管理檔案"),
    Network => ("Allow access from other devices", "允许其他设备访问", "允許其他裝置存取"),
    Port => ("Port", "端口", "連接埠"),
    PortHint => ("Use 0 to choose a free port automatically.", "设为 0，自动选择可用端口。", "設為 0，自動選擇可用的連接埠。"),
    Running => ("Sharing is active", "正在分享", "正在分享"),
    Stopped => ("Not sharing", "未开启分享", "尚未分享"),
    Busy => ("Please wait…", "请稍候…", "請稍候…"),
    ConfirmStop => ("Stop sharing?", "确定停止分享？", "確定停止分享？"),
    ConfirmClose => ("Close the app?", "关闭应用？", "關閉應用程式？"),
    ConfirmMessage => ("Stopping sharing will interrupt unfinished transfers.", "停止分享会中断尚未完成的传输。", "停止分享會中斷尚未完成的傳輸。"),
    Cancel => ("Keep sharing", "继续分享", "繼續分享"),
    Confirm => ("Stop now", "确定停止", "確定停止"),
    Transfers => ("Transfers", "传输记录", "傳輸記錄"),
    TransferHint => ("Records reset when sharing starts again. Sent files are not confirmed saved on the receiving device.", "重新开始分享会清空记录。文件已发送，不代表接收设备已保存。", "重新開始分享會清空記錄。檔案已傳送，不代表接收裝置已儲存。"),
    NoTransfers => ("File transfers will appear here.", "文件传输记录会显示在这里。", "檔案傳輸記錄會顯示在這裡。"),
    UploadKind => ("Upload", "上传", "上傳"),
    DownloadKind => ("Download", "下载", "下載"),
    CopyKind => ("Copy", "复制", "複製"),
    Active => ("In progress", "传输中", "傳輸中"),
    Published => ("Saved", "已保存", "已儲存"),
    Served => ("Sent", "已发送", "已傳送"),
    Interrupted => ("Interrupted", "已中断", "已中斷"),
    Failed => ("Failed", "失败", "失敗"),
    About => ("About", "关于", "關於"),
    CloseAbout => ("Close", "关闭", "關閉"),
    Preview => ("Native interface preview", "原生界面预览", "原生介面預覽"),
    Language => ("Language", "语言", "語言"),
    Theme => ("Theme", "主题", "主題"),
    Evergreen => ("Evergreen", "松绿", "松綠"),
    Tangerine => ("Tangerine", "橘橙", "橘橙"),
    Ocean => ("Ocean", "海蓝", "海藍"),
    Berry => ("Berry", "莓紫", "莓紫"),
    ReduceMotion => ("Reduce motion", "减少动画", "減少動畫"),
    ErrorSelect => ("Could not use that folder. Choose another folder.", "无法使用这个文件夹，请选择其他文件夹。", "無法使用這個資料夾，請選擇其他資料夾。"),
    ErrorStart => ("Could not start sharing. Check the folder, access key and port, then try again.", "无法开始分享。请检查文件夹、访问密码和端口后重试。", "無法開始分享。請檢查資料夾、存取密碼和連接埠後再試。"),
    ErrorStop => ("Sharing stopped, but transfer cleanup did not finish. Check interrupted transfers before trying again.", "分享已停止，但传输清理未完成。请检查中断的传输后再试。", "分享已停止，但傳輸清理未完成。請檢查中斷的傳輸後再試。"),
    ErrorPort => ("Enter a port number from 0 to 65535.", "请输入 0 到 65535 之间的端口号。", "請輸入 0 到 65535 之間的連接埠號碼。"),
    ErrorCopy => ("Could not copy the address. Select it and copy manually.", "无法复制地址，可选中地址后手动复制。", "無法複製位址，可選取位址後手動複製。"),
    ErrorBrowser => ("Could not open the browser. Copy the address and paste it into a browser.", "无法打开浏览器。请复制地址，粘贴到浏览器中打开。", "無法開啟瀏覽器。請複製位址，貼到瀏覽器中開啟。"),
    ErrorPicker => ("Could not open the folder chooser. Enter the folder path instead.", "无法打开文件夹选择器，可直接输入文件夹路径。", "無法開啟資料夾選擇器，可直接輸入資料夾路徑。"),
    AddressCopied => ("Address copied", "已复制地址", "已複製位址"),
    Public => ("No access key required", "无需访问密码", "不需存取密碼"),
    Protected => ("Access key required", "需要访问密码", "需要存取密碼"),
    Opening => ("Opening…", "正在打开…", "正在開啟…"),
    LocalOnly => ("Only this device", "仅此设备", "僅此裝置"),
    ByteUnit => ("bytes", "字节", "位元組"),
    NoAccounting => ("Size unavailable", "无法获取大小", "無法取得大小"),
    ErrorCommand => ("Could not complete this action. Try again in a moment.", "无法完成此操作，请稍后重试。", "無法完成此操作，請稍後再試。"),
    ErrorAssets => ("The browser interface is missing. Reinstall the complete app package.", "缺少浏览器界面，请重新安装完整的应用包。", "缺少瀏覽器介面，請重新安裝完整的應用程式套件。"),
    FolderPlaceholder => ("Folder path; use ~ for your home folder", "文件夹路径；~ 表示主目录", "資料夾路徑；~ 表示家目錄"),
    Home => ("Home", "主目录", "家目錄"),
    Desktop => ("Desktop", "桌面", "桌面"),
    Documents => ("Documents", "文档", "文件"),
    Downloads => ("Downloads", "下载", "下載"),
    Access => ("Permissions", "权限", "權限"),
    ReadOnly => ("View and download", "查看和下载", "檢視和下載"),
    ReadOnlyDetail => ("Others can view and download files without changing the folder.", "其他设备可以查看和下载文件，不能修改文件夹内容。", "其他裝置可以檢視和下載檔案，不能變更資料夾內容。"),
    Uploadable => ("Allow uploads", "允许上传", "允許上傳"),
    UploadableDetail => ("Others may upload files. Uploads do not overwrite existing files.", "允许其他设备上传文件，不会覆盖已有文件。", "允許其他裝置上傳檔案，不會覆寫既有檔案。"),
    Manageable => ("Allow file management", "允许管理文件", "允許管理檔案"),
    ManageableDetail => ("Others may create folders, rename, move and copy files. Deleting requires an access key.", "允许其他设备新建文件夹、重命名、移动和复制文件。删除文件需要访问密码。", "允許其他裝置新增資料夾、重新命名、移動和複製檔案。刪除檔案需要存取密碼。"),
    KeyPlaceholder => ("Optional — leave empty", "允许留空", "允許留空"),
    ShowKey => ("Show", "显示", "顯示"),
    HideKey => ("Hide", "隐藏", "隱藏"),
    Advanced => ("Network and port", "网络和端口", "網路和連接埠"),
    SharingFolder => ("Shared folder", "已分享的文件夹", "已分享的資料夾"),
    StopHint => ("Stop sharing to change the folder, access key, network access or port.", "更换文件夹、访问密码、网络访问设置或端口前，请先停止分享。", "更換資料夾、存取密碼、網路存取設定或連接埠前，請先停止分享。"),
    Scan => ("On another device, scan the code or open this address in a browser.", "在另一台设备上扫码，或在浏览器中打开这个地址。", "在另一台裝置上掃描 QR 碼，或在瀏覽器中開啟這個位址。"),
    Code => ("QR code", "二维码", "QR 碼"),
    SwitchConnection => ("Other connections", "其他连接", "其他連線"),
    LocalOnlyNote => ("This address works only on this device.", "此地址仅能在本机打开。", "此位址只能在本機開啟。"),
    NoLan => ("No address for other devices is available. Connect to Wi-Fi or Ethernet, then restart sharing.", "暂无可供其他设备访问的地址。连接 Wi-Fi 或有线网络后，重新开始分享。", "目前沒有可供其他裝置存取的位址。連上 Wi-Fi 或有線網路後，重新開始分享。"),
    CurrentPermissions => ("Current permissions", "当前权限", "目前權限"),
    StepChoose => ("Choose the folder to share.", "选择要分享的文件夹。", "選擇要分享的資料夾。"),
    StepStart => ("Start sharing.", "开始分享。", "開始分享。"),
    StepScan => ("Open the address on another device, or scan the QR code.", "在另一台设备上打开地址，或扫描二维码。", "在另一台裝置上開啟位址，或掃描 QR 碼。"),
    Appearance => ("Appearance", "外观", "外觀"),
    FollowSystem => ("System", "跟随系统", "依系統設定"),
    Light => ("Light", "浅色", "淺色"),
    Dark => ("Dark", "深色", "深色"),
    CutText => ("Cut", "剪切", "剪下"),
    CopyText => ("Copy", "复制", "複製"),
    PasteText => ("Paste", "粘贴", "貼上"),
    SelectAll => ("Select all", "全选", "全選"),
    LinkWifi => ("Wi-Fi", "Wi-Fi", "Wi-Fi"),
    LinkWired => ("Wired network", "有线网络", "有線網路"),
    LinkUnknown => ("Network connection", "网络连接", "網路連線"),
    LinkVirtual => ("Virtual or VPN connection", "虚拟或 VPN 连接", "虛擬或 VPN 連線"),
    LinkLoopback => ("This device only", "仅本机", "僅本機"),
    PermBrowse => ("View and download", "查看和下载", "檢視和下載"),
    PermUpload => ("Upload", "上传", "上傳"),
    PermManage => ("Manage files", "管理文件", "管理檔案"),
    PermRename => ("Rename", "重命名", "重新命名"),
    PermDelete => ("Delete", "删除", "刪除"),
    DeleteKeyHint => ("Deleting files requires an access key.", "删除文件需要访问密码。", "刪除檔案需要存取密碼。"),
    PermissionTiming => ("Changes apply to new requests. Transfers already in progress keep their original permissions.", "更改对新请求生效，正在进行的传输保留原有权限。", "變更對新請求生效，進行中的傳輸保留原有權限。"),
    ApplyPermissions => ("Apply permissions", "应用权限", "套用權限"),
    ApplyingPermissions => ("Applying permissions…", "正在应用权限…", "正在套用權限…"),
    PermissionsApplied => ("Permissions updated.", "权限已更新。", "權限已更新。"),
    ErrorPermissions => ("Could not update permissions. Check the permissions and access key, then try again.", "无法更新权限。请检查权限和访问密码后重试。", "無法更新權限。請檢查權限和存取密碼後再試。"),
    Allowed => ("allowed", "允许", "允許"),
    NotAllowed => ("not allowed", "不允许", "不允許"),
    ErrorResources => ("The browser interface is missing or inside the folder to be shared. Reinstall the complete app package or choose another folder.", "浏览器界面缺失，或位于要分享的文件夹内。请重新安装完整的应用包，或选择其他文件夹。", "瀏覽器介面遺失，或位於要分享的資料夾內。請重新安裝完整的應用程式套件，或選擇其他資料夾。"),
    ErrorKey => ("The access key cannot contain only spaces. Enter a key or leave it empty.", "访问密码不能只有空格。请输入密码或留空。", "存取密碼不能只有空格。請輸入密碼或留空。"),
    ErrorPortInUse => ("That port is already in use. Choose another port, or use 0 to pick one automatically.", "该端口已被占用。请换一个端口，或设为 0 自动选择。", "該連接埠已被占用。請換一個連接埠，或設為 0 自動選擇。"),
    ErrorPortUnavailable => ("This port is unavailable. Choose a port from 1024 to 65535, or use 0.", "无法使用这个端口。请选择 1024 到 65535 之间的端口，或设为 0。", "無法使用這個連接埠。請選擇 1024 到 65535 之間的連接埠，或設為 0。"),
    ReadinessError => ("Could not open the app. Close it and try again.", "应用启动失败，请关闭后重新打开。", "應用程式啟動失敗，請關閉後重新開啟。"),
    CommonFolders => ("Common folders", "常用文件夹", "常用資料夾"),
    ConnectionHeading => ("Connect another device", "连接另一台设备", "連接另一台裝置"),
    KeyShortHint => ("Optional. Deleting files requires a key.", "可选。删除文件需要密码。", "非必填。刪除檔案需要密碼。"),
    CustomPermissions => ("Custom permissions", "自定义权限", "自訂權限"),
    CustomPermissionsDetail => ("Each permission is set separately below.", "可在下方分别设置每项权限。", "可在下方分別設定每項權限。"),
    PermissionsBrowserHint => ("Reload the browser page to see the updated actions.", "刷新浏览器页面后，即可看到更新后的操作。", "重新載入瀏覽器頁面後，即可看到更新後的操作。"),
    Diagnostics => ("Diagnostics", "诊断", "診斷"),
    DiagnosticClose => ("Close diagnostics", "关闭诊断", "關閉診斷"),
    DiagnosticStopped => ("Start sharing to use diagnostics.", "开始分享后可使用诊断。", "開始分享後可使用診斷。"),
    DiagnosticCurrentBuffer => ("Current buffer: {buffer} KiB", "当前缓冲区：{buffer} KiB", "目前緩衝區：{buffer} KiB"),
    DiagnosticBuffer => ("Download buffer", "下载缓冲区", "下載緩衝區"),
    DiagnosticConnections => ("Connections", "连接数", "連線數"),
    DiagnosticPath => ("File path in the shared folder", "分享文件夹内的文件路径", "分享資料夾內的檔案路徑"),
    DiagnosticPathHint => ("Enter a file path relative to the shared folder.", "输入相对于分享文件夹的文件路径。", "輸入相對於分享資料夾的檔案路徑。"),
    DiagnosticApply => ("Apply buffer", "应用缓冲区设置", "套用緩衝區設定"),
    DiagnosticRestore => ("Restore default", "恢复默认设置", "還原預設設定"),
    DiagnosticRun => ("Run read-only test", "运行只读测试", "執行唯讀測試"),
    DiagnosticRunning => ("Testing…", "正在测试…", "正在測試…"),
    DiagnosticCancel => ("Cancel test", "取消测试", "取消測試"),
    DiagnosticCanceled => ("Test canceled", "测试已取消", "測試已取消"),
    DiagnosticThroughput => ("Same-device throughput", "本机读取吞吐量", "本機讀取吞吐量"),
    DiagnosticBoundary => ("Reads up to the first 64 MiB of the shared file on this device and stops within 30 seconds. This measures same-device throughput; it does not establish network speed or file integrity.", "从本机分享的文件中读取开头最多 64 MiB，30 秒内结束。结果仅反映本机读取吞吐量，不能证明网络速度或文件完整性。", "從本機分享的檔案中讀取開頭最多 64 MiB，30 秒內結束。結果僅反映本機讀取吞吐量，不能證明網路速度或檔案完整性。"),
    DiagnosticTemporary => ("Buffer changes apply to new downloads. Closing diagnostics or stopping sharing restores the default.", "缓冲区更改对新下载生效。关闭诊断或停止分享后恢复默认设置。", "緩衝區變更對新下載生效。關閉診斷或停止分享後會還原預設設定。"),
    DiagnosticBytes => ("Bytes read", "已读取字节", "已讀取位元組"),
    DiagnosticDuration => ("Duration", "耗时", "耗時"),
    DiagnosticFailure => ("Could not complete the test. Check the file path and try again.", "无法完成测试。请检查文件路径后重试。", "無法完成測試。請檢查檔案路徑後再試。"),
    DiagnosticPathError => ("Enter a valid file path relative to the shared folder.", "请输入分享文件夹内的有效相对文件路径。", "請輸入分享資料夾內的有效相對檔案路徑。"),
    DiagnosticConnectionsError => ("Choose 1, 2, 4 or 8 connections.", "请选择 1、2、4 或 8 个连接。", "請選擇 1、2、4 或 8 個連線。"),
    DiagnosticEnableAdvice => ("Enable diagnostics before running a test.", "启用诊断后再运行测试。", "啟用診斷後再執行測試。"),
    DiagnosticWait => ("Wait for the test to finish, or cancel it first.", "请等待测试结束，或先取消测试。", "請等待測試結束，或先取消測試。"),
    DiagnosticTimeout => ("The test reached the 30-second limit. Try a smaller file.", "测试已达到 30 秒时限。请尝试较小的文件。", "測試已達到 30 秒時限。請嘗試較小的檔案。"),
    DiagnosticEmpty => ("Choose a nonempty file with at least one byte per connection.", "请选择非空文件，每个连接至少需要一个字节。", "請選擇非空檔案，每個連線至少需要一個位元組。"),
    DiagnosticFileError => ("The file is unavailable or access is denied. Check the path and permissions.", "文件不可用或无权访问。请检查路径和权限。", "檔案無法使用或沒有存取權限。請檢查路徑和權限。"),
    DiagnosticEnableError => ("Could not enable diagnostics. Close this panel and try again.", "无法启用诊断。请关闭此面板后重试。", "無法啟用診斷。請關閉此面板後再試。"),
    DiagnosticApplyError => ("Could not change the buffer. Try again after the test ends.", "无法更改缓冲区。请在测试结束后重试。", "無法變更緩衝區。請在測試結束後再試。"),
    DiagnosticCancelError => ("Could not cancel the test. Try again or stop sharing.", "无法取消测试。请重试或停止分享。", "無法取消測試。請重試或停止分享。"),
    DiagnosticCloseError => ("Could not close diagnostics. Try again or stop sharing.", "无法关闭诊断。请重试或停止分享。", "無法關閉診斷。請重試或停止分享。"),
}
