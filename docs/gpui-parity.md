# NekoDrop · GPUI 与原版逐项验收

基线：WPF fbe4051fd0b84e0da7614ebb378890bab67861fc。撤回的 Alpha 不是基线。方框只在原版与 GPUI 同一条件实测一致并附证据后勾选。实现、编译或后端自测均不能单独勾选。未验证、占位、假数据、截图替代实时界面均阻止发布。

顺序：窗口和生命周期 → 登录 → 插件 → 主面板和协议 → Finder、浮窗、历史、无线、设置、托盘、更新 → 所有样式和动效。每项同时核对静态像素、触发方式、数据变化、异常与恢复。
下表含人工场景及从 XAML/C# 提取的核查点，可能交叉或有遗漏；不以行数作为完成率。动态生成控件、所有分支和主题需在逐项走查中继续展开。


### 主面板 · 全局

- [ ] G0001 托盘首次打开和重复激活，鼠标屏、四边任务栏、负坐标、100/125/150/200% DPI、低分辨率；420×700 上限、12 DIP 边距
- [ ] G0002 标题栏拖动命中与按钮互斥、关闭后重开、Alt+F4、切屏、休眠唤醒、显示器拔除
- [ ] G0003 失焦收起、启动宽限 600ms、按下拖入保持、400ms 托盘去抖、模态框保活

### 动效 · 全局

- [ ] G0004 面板打开 260ms ±18、收起 140ms ±14、原版 FluentEase、反向打断、系统关闭动画

### Apple ID · 全局

- [ ] G0005 设置入口、启用关闭、凭据遮挡、Tab/Enter/Esc、错误、取消、二次验证、登录、登出、身份持久化
- [ ] G0006 Mac 导入自动查找、手选、解密失败重试、刷新通讯录、VCF 导入、重置 ADI、仅联系人权限、收发验证

### 插件 · 全局

- [ ] G0007 商店入口、已安装/在线/来源、搜索筛选、权限详情、签名和摘要、确认与取消
- [ ] G0008 安装、升级、批量升级、启停、移除、失败恢复、实际收发、重启持久化、依赖冲突
- [ ] G0009 内置模块选择、应用/放弃、源增删、刷新失败、离线缓存、主题预览安装与切换

### 雷达 · 全局

- [ ] G0010 空、待机、启动、异常、服务离线、无卡、设备进入离开与改名、排序、列表网格雷达切换

### 收发 · 全局

- [ ] G0011 拖放、右键、粘贴文字/链接/图片/文件夹、暂存增删、多选、默认目标、断线、重试、取消、拒绝
- [ ] G0012 接收弹窗、验证码、冲突改名、时间戳、自动整理、HEIC、通知点击、传输速度与进度、完成/失败状态

### Finder · 全局

- [ ] G0013 入口、位置尺寸持久化、搜索、设备列表、拖放、打开文件与文件夹、发送菜单

### 浮窗 · 全局

- [ ] G0014 全局拖入退出、胶囊、展开、固定、自由移动、多屏比例、默认目标、暂存、发送反馈、菜单

### 历史 · 全局

- [ ] G0015 发送接收筛选、日期分组、链接和文本、预览、打开目录、复制、单条移除、清空确认

### 无线 · 全局

- [ ] G0016 网卡切换、Wi-Fi 扫描/连接/忘记、密码、门户、热点、并发、还卡、诊断与故障恢复

### 设置 · 全局

- [ ] G0017 所有标签、滚动、焦点、悬停、禁用、输入法、保存、放弃、重启一致性

### 托盘 · 全局

- [ ] G0018 图标、菜单、快捷键、开机启动、后台、单实例唤起、外壳扩展、退出时停止任务

### 更新 · 全局

- [ ] G0019 手动/自动、通道、镜像、提示横幅、下载、取消、哈希失败、覆盖升级、清理和回退

### 外观 · 全局

- [ ] G0020 原始字号字重、字形、图标、背景材质、圆角阴影、颜色、明暗主题、语言、皮肤、无障碍、缩放

### 动效 · 全局

- [ ] G0021 逐段录制悬停/按下/焦点、切换、滚动、弹层、涟漪、弹性进退、进度、完成、失败、浮窗；核对曲线、时长、停帧与中断

### 协议 · 全局

- [ ] G0022 AirDrop：发现、配对与信任管理
- [ ] G0023 AirDrop：实机发送、取消、失败重试
- [ ] G0024 AirDrop：实机接收、拒绝、保存并核对哈希
- [ ] G0025 LocalSend：发现、配对与信任管理
- [ ] G0026 LocalSend：实机发送、取消、失败重试
- [ ] G0027 LocalSend：实机接收、拒绝、保存并核对哈希
- [ ] G0028 Quick Share：发现、配对与信任管理
- [ ] G0029 Quick Share：实机发送、取消、失败重试
- [ ] G0030 Quick Share：实机接收、拒绝、保存并核对哈希
- [ ] G0031 华为分享：发现、配对与信任管理
- [ ] G0032 华为分享：实机发送、取消、失败重试
- [ ] G0033 华为分享：实机接收、拒绝、保存并核对哈希
- [ ] G0034 OPPO 互传：发现、配对与信任管理
- [ ] G0035 OPPO 互传：实机发送、取消、失败重试
- [ ] G0036 OPPO 互传：实机接收、拒绝、保存并核对哈希
- [ ] G0037 小米扫码与澎湃 OS：发现、配对与信任管理
- [ ] G0038 小米扫码与澎湃 OS：实机发送、取消、失败重试
- [ ] G0039 小米扫码与澎湃 OS：实机接收、拒绝、保存并核对哈希
- [ ] G0040 第三方传输插件：发现、配对与信任管理
- [ ] G0041 第三方传输插件：实机发送、取消、失败重试
- [ ] G0042 第三方传输插件：实机接收、拒绝、保存并核对哈希

### 像素 · 全局

- [ ] G0043 appleid.png · 原图 SHA256 b2eb455f92bb36a37765f47ee3ac96e0ac86e6c19adb0d9d1c0e97fd009f57c9 · 同环境同状态逐像素差值为 0
- [ ] G0044 confirm.png · 原图 SHA256 0739cef023c879bad70c00e7e6962813e6dc64543379c6437450a5e548ecfd77 · 同环境同状态逐像素差值为 0
- [ ] G0045 drag-float-expand.png · 原图 SHA256 5896eccbf43973b929f53ba7403dd0297298ba587d3dce01fafd2a8bde3b6e8d · 同环境同状态逐像素差值为 0
- [ ] G0046 drag-float-pill-default.png · 原图 SHA256 b4780cbf0df1b969add1dccc34810b515b27e757bdf5ab01c6212f8971dbbb6c · 同环境同状态逐像素差值为 0
- [ ] G0047 drag-float-pill.png · 原图 SHA256 e619b4c62195f99f2d5201a61559b8839f79b27f8accbb066038943fdcec85a0 · 同环境同状态逐像素差值为 0
- [ ] G0048 drag-float-pinned.png · 原图 SHA256 ebd0dfbc8dbb80ce73d0697f211afd7f1009e7b9e17df7f253134893d3eb027e · 同环境同状态逐像素差值为 0
- [ ] G0049 drag-float-staged.png · 原图 SHA256 0f17b64b693bf2c4e23c74e2a6931ff94be73efd3eb5ed05814b69831bbc6132 · 同环境同状态逐像素差值为 0
- [ ] G0050 finder.png · 原图 SHA256 40a6e04c892b6eb05d7142a610fa8450a091d22f45d49b3528be79908a56a44c · 同环境同状态逐像素差值为 0
- [ ] G0051 history.png · 原图 SHA256 6a5051691a4faa37efa82ccfd4b41e164a626066c190a3d3ac85610c2de343c1 · 同环境同状态逐像素差值为 0
- [ ] G0052 main-done.png · 原图 SHA256 cd0809f4f8d1ac3edea9520dcc5dd28f3c868de553b74c0ba5f31439c69ed867 · 同环境同状态逐像素差值为 0
- [ ] G0053 main-empty.png · 原图 SHA256 c9fbf3916f5a98b014c5fd12baf6917b22fced41bd7c880c1ac237233b6fb16c · 同环境同状态逐像素差值为 0
- [ ] G0054 main-error.png · 原图 SHA256 1a2315aaf49ebf38f7ce98975f331f5a714fb84a8dbac4b933f9b87e07224765 · 同环境同状态逐像素差值为 0
- [ ] G0055 main-list.png · 原图 SHA256 6e54b3a442ca4b21bcd3f9de985be58c0d5c1ed36e9244b51ec224a263210a66 · 同环境同状态逐像素差值为 0
- [ ] G0056 main-nocard.png · 原图 SHA256 1a2103aeab73911c9038cbcb8dec251031ea5ca86b9e916128482c8d5426c4db · 同环境同状态逐像素差值为 0
- [ ] G0057 main-noservice.png · 原图 SHA256 3e9b30c63ff8859ba416b9464f290af0e332cfdcba2943d854536a012e29e8f1 · 同环境同状态逐像素差值为 0
- [ ] G0058 main-off.png · 原图 SHA256 ace19f585113c75871c73c31a48a5e78e4011a225115070770f0b44c429c1bdc · 同环境同状态逐像素差值为 0
- [ ] G0059 main-receiving.png · 原图 SHA256 f350b447b7578df92d36686681c3a90de2aa78a0a0dd9ccdf3bc7e52725b3b22 · 同环境同状态逐像素差值为 0
- [ ] G0060 main-standby.png · 原图 SHA256 d8f0b3973d9a8202e8ad07293dbdb8a1d2b335652eb51bdd407cfd45585988d3 · 同环境同状态逐像素差值为 0
- [ ] G0061 main-starting.png · 原图 SHA256 664c6549dc1d25ef921cc93fa7fd64b36fc9cec446976a5c127946b3240e7935 · 同环境同状态逐像素差值为 0
- [ ] G0062 main.png · 原图 SHA256 44064bec9b992a81ee54105588243fa0a9ef45983376a60e21d2bc1537b5ccf6 · 同环境同状态逐像素差值为 0
- [ ] G0063 module-dialog.png · 原图 SHA256 b94f15a5a4de365fd48cc3041de8f7d9062a7f71c108ccd643e76f4a701776d1 · 同环境同状态逐像素差值为 0
- [ ] G0064 motion-receive.png · 原图 SHA256 9aff2c2e50c22fd5ddae1d8f8fc22383f219aaa2198e617ecb70890e9ea350b0 · 同环境同状态逐像素差值为 0
- [ ] G0065 motion-send.png · 原图 SHA256 321a6e5131816ecf77ee9dcfd0b81c7b5bbdc4d23ba39dfb5a342ef71ef1f79e · 同环境同状态逐像素差值为 0
- [ ] G0066 send.png · 原图 SHA256 47acadc149681b9277259a72de07a3f2a3875e9cb63f575cf32f6a124c49e6c1 · 同环境同状态逐像素差值为 0
- [ ] G0067 settings-appleid.png · 原图 SHA256 2e1908187561479d0a73caa4deefb3e366e13b70adce322e8a9800a2dc3ed49e · 同环境同状态逐像素差值为 0
- [ ] G0068 settings-general-drag.png · 原图 SHA256 1ab4aa9557a4c51f5e4b44908a7e23ea854e4b79af11a9c1fca27388caef30cf · 同环境同状态逐像素差值为 0
- [ ] G0069 settings-general.png · 原图 SHA256 d14eb6ae486ed383c4205fc83bba45137af15c5b17b69daf6eed0b60c2b0da49 · 同环境同状态逐像素差值为 0
- [ ] G0070 settings-hardware.png · 原图 SHA256 7a13d7c116d653101de8fd77343ad6f0813b1119eefefec34242de0f8c682b7c · 同环境同状态逐像素差值为 0
- [ ] G0071 settings-mta-empty.png · 原图 SHA256 702f649681b6247937d5d6e2c00a49bdd9d671a2578289609a2ae4ed1f65f26d · 同环境同状态逐像素差值为 0
- [ ] G0072 settings-mta.png · 原图 SHA256 9cb08b4d073cb7aa7d4a5193bbeb2f704db5a31d8a9b7f1b6b313ceeca5627ff · 同环境同状态逐像素差值为 0
- [ ] G0073 settings-network.png · 原图 SHA256 7515266b816a0674dca95399800b86bcf1bac8375bf2184d5eba449815d35cd7 · 同环境同状态逐像素差值为 0
- [ ] G0074 settings-plugins.png · 原图 SHA256 f142dbb10318d561aaf969f74a83c50affa78c984b551d32bba38445886f2ac3 · 同环境同状态逐像素差值为 0
- [ ] G0075 settings-updates.png · 原图 SHA256 cb13350105ac2c7db274ecebb8cc08238930863fe08fc9ce86fe744f74bae639 · 同环境同状态逐像素差值为 0
- [ ] G0076 tray.png · 原图 SHA256 c82ce9107471e5ef16f52860935d8fd0015cf8f33d20fd68b145263a42828ad5 · 同环境同状态逐像素差值为 0
- [ ] G0077 warning.png · 原图 SHA256 0b8fc4f81efe9b9a72915d234e50218ad47589be3820e213a7329a92387598d9 · 同环境同状态逐像素差值为 0
- [ ] G0078 wifi-windows.png · 原图 SHA256 229afc95d96aea914fb6ff21fab4e03064fe2e1d7abbf7933261c9c64a4813d3 · 同环境同状态逐像素差值为 0
- [ ] G0079 wifi.png · 原图 SHA256 1ff3154fe708b94cee190ccc0d14849166b874b4c1ecce4f6e7afa27211dbc4f · 同环境同状态逐像素差值为 0
- [ ] G0080 xiaomi-pair.png · 原图 SHA256 1b3a9fa24e06d44558311086c60bd83bfe1273189f1945c621c2f20e0d5e15a3 · 同环境同状态逐像素差值为 0

### 动态绑定 · app/client/App.Devices.cs

- [ ] G0081 [L66](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Devices.cs#L66) Model.Devices.CollectionChanged += (_, e) =&gt;
- [ ] G0082 [L74](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Devices.cs#L74) d.PropertyChanged += OnDeviceIdentityChanged;
- [ ] G0083 [L103](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Devices.cs#L103) item.Click += (_, _) =&gt; ToggleDefaultDevice(d);
- [ ] G0084 [L125](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Devices.cs#L125) mi.Click += (_, _) =&gt; SendPluginUiAction(plugin, &quot;peer&quot;, actionId, peerId);

### 逻辑 · app/client/App.Devices.cs

- [ ] G0085 [L18](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Devices.cs#L18) void SyncMtaRadioYield
- [ ] G0086 [L37](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Devices.cs#L37) public bool IsDefaultDevice
- [ ] G0087 [L39](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Devices.cs#L39) public bool ToggleDefaultDevice
- [ ] G0088 [L49](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Devices.cs#L49) public void SetDefaultTargets
- [ ] G0089 [L56](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Devices.cs#L56) public void ReloadDefaultTargets
- [ ] G0090 [L63](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Devices.cs#L63) void AttachDefaultDeviceSync
- [ ] G0091 [L79](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Devices.cs#L79) void OnDeviceIdentityChanged
- [ ] G0092 [L86](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Devices.cs#L86) public System.Windows.Controls.ContextMenu CreateDeviceContextMenu
- [ ] G0093 [L134](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Devices.cs#L134) public void LookOn

### 逻辑 · app/client/App.Engine.cs

- [ ] G0094 [L18](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Engine.cs#L18) void StartEngine
- [ ] G0095 [L31](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Engine.cs#L31) Task UpdateEngine
- [ ] G0096 [L40](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Engine.cs#L40) async Task RunEngine
- [ ] G0097 [L50](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Engine.cs#L50) var
- [ ] G0098 [L70](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Engine.cs#L70) void LookForAirDrop
- [ ] G0099 [L82](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Engine.cs#L82) static bool ProgressTooSoon
- [ ] G0100 [L97](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Engine.cs#L97) internal static void EngineLog
- [ ] G0101 [L114](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Engine.cs#L114) static int AwdlIndex
- [ ] G0102 [L131](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Engine.cs#L131) async void EngineWatchdog
- [ ] G0103 [L161](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Engine.cs#L161) public void RestartEngine

### 逻辑 · app/client/App.Events.cs

- [ ] G0104 [L17](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Events.cs#L17) internal static bool ShouldAutoAcceptOffer
- [ ] G0105 [L36](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Events.cs#L36) void SweepStale
- [ ] G0106 [L45](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Events.cs#L45) void OnServiceState
- [ ] G0107 [L98](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Events.cs#L98) public static string UnsupportedNetworkText
- [ ] G0108 [L108](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Events.cs#L108) static string WifiText
- [ ] G0109 [L117](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Events.cs#L117) void DropProtocol
- [ ] G0110 [L128](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Events.cs#L128) string RequestProtocolName
- [ ] G0111 [L131](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Events.cs#L131) internal static string ProtocolDisplayName
- [ ] G0112 [L142](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Events.cs#L142) void OnEngine
- [ ] G0113 [L402](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Events.cs#L402) AddHistory

### 动态绑定 · app/client/App.Rust.cs

- [ ] G0114 [L21](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Rust.cs#L21) desktop.Frame += frame =&gt; Dispatcher.BeginInvoke(() =&gt; DesktopFrame(frame));
- [ ] G0115 [L27](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Rust.cs#L27) air.Event += DispatchEngine;
- [ ] G0116 [L28](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Rust.cs#L28) air.Event += o =&gt; { if (!ProgressTooSoon(o)) EngineLog(o.ToJsonString()); };
- [ ] G0117 [L29](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Rust.cs#L29) air.Log += EngineLog;

### 逻辑 · app/client/App.Rust.cs

- [ ] G0118 [L13](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Rust.cs#L13) public App
- [ ] G0119 [L15](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Rust.cs#L15) internal App
- [ ] G0120 [L35](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Rust.cs#L35) ProtocolSpec DesktopSpec
- [ ] G0121 [L37](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Rust.cs#L37) ProtocolSpec Unavailable
- [ ] G0122 [L65](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Rust.cs#L65) void DesktopFrame
- [ ] G0123 [L103](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Rust.cs#L103) void DispatchEngine
- [ ] G0124 [L109](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Rust.cs#L109) void DropRemote
- [ ] G0125 [L123](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Rust.cs#L123) async Task RecoverDesktopAsync
- [ ] G0126 [L143](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Rust.cs#L143) internal async Task&lt;bool&gt; HoldPluginAsync

### 动态绑定 · app/client/App.RustSmoke.cs

- [ ] G0127 [L65](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.RustSmoke.cs#L65) Engine.Remote.Event += o =&gt;
- [ ] G0128 [L83](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.RustSmoke.cs#L83) Protocols.Event += (name, o) =&gt;

### 逻辑 · app/client/App.RustSmoke.cs

- [ ] G0129 [L11](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.RustSmoke.cs#L11) static int RunDesktopSmoke
- [ ] G0130 [L24](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.RustSmoke.cs#L24) async Task DesktopSmokeAsync

### 动态绑定 · app/client/App.Snapshots.cs

- [ ] G0131 [L177](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Snapshots.cs#L177) (&quot;tray&quot;, () =&gt; { var m = new TrayMenu(); m.Loaded += (_, _) =&gt; m.OpenModes(); return m; }, 0),
- [ ] G0132 [L179](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Snapshots.cs#L179) (&quot;main-done&quot;, () =&gt; { asking.Receiving = false; var w = Main(&quot;ready&quot;); w.Loaded += (_, _) =&gt; Dispatcher.BeginInvoke(Model.RaiseStored);
- [ ] G0133 [L330](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Snapshots.cs#L330) timer.Tick += (_, _) =&gt; { timer.Stop(); frame.Continue = false; };

### 动效调用 · app/client/App.Snapshots.cs

- [ ] G0134 [L79](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Snapshots.cs#L79) Motion.ForceOn = true;

### 逻辑 · app/client/App.Snapshots.cs

- [ ] G0135 [L19](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Snapshots.cs#L19) internal bool OpenPanelForTest
- [ ] G0136 [L22](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Snapshots.cs#L22) internal void ReleasePanelForTest
- [ ] G0137 [L24](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Snapshots.cs#L24) async Task LiveSnapshot
- [ ] G0138 [L52](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Snapshots.cs#L52) void Snapshot
- [ ] G0139 [L105](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Snapshots.cs#L105) Window Main
- [ ] G0140 [L244](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Snapshots.cs#L244) void MotionStrips
- [ ] G0141 [L258](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Snapshots.cs#L258) Strip
- [ ] G0142 [L261](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Snapshots.cs#L261) Strip
- [ ] G0143 [L266](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Snapshots.cs#L266) void Strip
- [ ] G0144 [L314](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Snapshots.cs#L314) static T? FindChild&lt;T&gt;
- [ ] G0145 [L326](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Snapshots.cs#L326) void Pump

### 动态绑定 · app/client/App.Transfers.cs

- [ ] G0146 [L200](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Transfers.cs#L200) window.Closed += (_, _) =&gt;

### 逻辑 · app/client/App.Transfers.cs

- [ ] G0147 [L28](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Transfers.cs#L28) public SpeedMeter
- [ ] G0148 [L35](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Transfers.cs#L35) public double? Sample
- [ ] G0149 [L52](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Transfers.cs#L52) static string? UpdateSpeed
- [ ] G0150 [L73](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Transfers.cs#L73) void OnPluginCall
- [ ] G0151 [L75](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Transfers.cs#L75) string Str
- [ ] G0152 [L163](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Transfers.cs#L163) public IReadOnlyList&lt;ModuleMenuItem&gt; PluginPeerMenu
- [ ] G0153 [L167](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Transfers.cs#L167) void SetPluginBar
- [ ] G0154 [L174](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Transfers.cs#L174) void SetPluginMenu
- [ ] G0155 [L181](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Transfers.cs#L181) internal void ClearPluginUi
- [ ] G0156 [L187](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Transfers.cs#L187) public void SendPluginUiAction
- [ ] G0157 [L196](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Transfers.cs#L196) void ShowModuleDialog
- [ ] G0158 [L214](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Transfers.cs#L214) void CloseModuleDialog
- [ ] G0159 [L219](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Transfers.cs#L219) void SaveHistory
- [ ] G0160 [L225](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Transfers.cs#L225) public void AddHistory
- [ ] G0161 [L227](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Transfers.cs#L227) void AddHistoryBatch
- [ ] G0162 [L235](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Transfers.cs#L235) public void RemoveHistory
- [ ] G0163 [L241](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Transfers.cs#L241) public void ClearHistory
- [ ] G0164 [L247](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Transfers.cs#L247) public void Answer
- [ ] G0165 [L274](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Transfers.cs#L274) void AttachAsk
- [ ] G0166 [L276](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Transfers.cs#L276) void DetachAsk
- [ ] G0167 [L290](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Transfers.cs#L290) public void CancelTransfer
- [ ] G0168 [L316](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Transfers.cs#L316) public bool SendDropped
- [ ] G0169 [L324](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Transfers.cs#L324) public void SendTo
- [ ] G0170 [L331](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Transfers.cs#L331) public bool SendFilesTo
- [ ] G0171 [L354](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Transfers.cs#L354) void SendFilesToDevice
- [ ] G0172 [L391](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Transfers.cs#L391) async Task SendAirDropFilesWithIconAsync
- [ ] G0173 [L409](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Transfers.cs#L409) static string OutgoingSummary
- [ ] G0174 [L415](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Transfers.cs#L415) internal void RecordOutgoing
- [ ] G0175 [L436](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Transfers.cs#L436) internal static void ShowSendError
- [ ] G0176 [L443](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Transfers.cs#L443) async Task HandleStoredAsync
- [ ] G0177 [L608](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Transfers.cs#L608) async Task TryRelayAsync
- [ ] G0178 [L611](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Transfers.cs#L611) Device? FindTarget
- [ ] G0179 [L652](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Transfers.cs#L652) static double Num
- [ ] G0180 [L662](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Transfers.cs#L662) static string Describe

### 动态绑定 · app/client/App.Tray.cs

- [ ] G0181 [L33](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Tray.cs#L33) Microsoft.Win32.SystemEvents.UserPreferenceChanged += (_, e) =&gt;
- [ ] G0182 [L39](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Tray.cs#L39) _tray.MouseClick += (_, a) =&gt;
- [ ] G0183 [L132](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Tray.cs#L132) _trayMenu.Closed += (_, _) =&gt; { if (_trayMenu is { IsLoaded: false }) _trayMenu = null; };

### 逻辑 · app/client/App.Tray.cs

- [ ] G0184 [L23](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Tray.cs#L23) void CreateTray
- [ ] G0185 [L60](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Tray.cs#L60) public void RefreshTrayIcon
- [ ] G0186 [L68](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Tray.cs#L68) internal static
- [ ] G0187 [L83](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Tray.cs#L83) internal static string TrayHoverText
- [ ] G0188 [L92](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Tray.cs#L92) void RefreshTrayStatus
- [ ] G0189 [L108](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Tray.cs#L108) internal static bool TrayRefreshDue
- [ ] G0190 [L112](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Tray.cs#L112) System.Drawing.Icon TrayIcon
- [ ] G0191 [L124](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Tray.cs#L124) void ShowTrayMenu
- [ ] G0192 [L136](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Tray.cs#L136) public void QuitApp
- [ ] G0193 [L143](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Tray.cs#L143) public static void RunReport

### 逻辑 · app/client/App.Updates.cs

- [ ] G0194 [L21](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Updates.cs#L21) public async Task&lt;Updater.CheckResult&gt; CheckForUpdateDetailed
- [ ] G0195 [L41](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Updates.cs#L41) public async Task&lt;Updater.Release?&gt; CheckForUpdate
- [ ] G0196 [L44](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Updates.cs#L44) public async Task&lt;string&gt; InstallUpdate

### 动态绑定 · app/client/App.Windows.cs

- [ ] G0197 [L37](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Windows.cs#L37) t.Tick += (_, _) =&gt;
- [ ] G0198 [L53](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Windows.cs#L53) w.Closed += (_, _) =&gt; { if (_send == w) _send = null; if (!HasLookingPanel) StopLookingLater(); };
- [ ] G0199 [L109](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Windows.cs#L109) _settings.Closed += (s, _) =&gt; { if (_settings == s) _settings = null; };
- [ ] G0200 [L119](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Windows.cs#L119) w.Closed += (s, _) =&gt; { if (_history == s) _history = null; };
- [ ] G0201 [L164](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Windows.cs#L164) _dragWatcher.DragStarted += () =&gt; EnsureDragFloat().ShowPeek();
- [ ] G0202 [L165](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Windows.cs#L165) _dragWatcher.DragEnded += () =&gt; _dragFloat?.OnGlobalDragEnded();
- [ ] G0203 [L193](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Windows.cs#L193) w.Closed += (_, _) =&gt; { if (_dragFloat == w) _dragFloat = null; ReportPanelVisibility(); };
- [ ] G0204 [L306](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Windows.cs#L306) _finderWindow.Closed += (_, _) =&gt; { _finderWindow = null; if (!HasLookingPanel) StopLookingLater(); };
- [ ] G0205 [L385](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Windows.cs#L385) w.Closed += (_, _) =&gt; { if (_window == w) _window = null; };
- [ ] G0206 [L403](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Windows.cs#L403) panel.IsVisibleChanged += (_, _) =&gt; ReportPanelVisibility();
- [ ] G0207 [L404](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Windows.cs#L404) panel.StateChanged += (_, _) =&gt; ReportPanelVisibility();
- [ ] G0208 [L405](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Windows.cs#L405) panel.Closed += (_, _) =&gt; ReportPanelVisibility();
- [ ] G0209 [L407](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Windows.cs#L407) panel.Activated += (_, _) =&gt; Dispatcher.BeginInvoke(() =&gt; WakeOnReturn(panel), System.Windows.Threading.DispatcherPriority.Background);
- [ ] G0210 [L457](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Windows.cs#L457) _lookTimer.Tick += (_, _) =&gt;
- [ ] G0211 [L477](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Windows.cs#L477) _wifiWindow.Closed += (_, _) =&gt; _wifiWindow = null;

### 逻辑 · app/client/App.Windows.cs

- [ ] G0212 [L24](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Windows.cs#L24) void ScheduleSendWindowDefaultAutoSend
- [ ] G0213 [L32](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Windows.cs#L32) System.Windows.Threading.DispatcherTimer CreateSendArgsAutoTimer
- [ ] G0214 [L47](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Windows.cs#L47) public void ShowSendWindow
- [ ] G0215 [L70](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Windows.cs#L70) void EnsureStyles
- [ ] G0216 [L105](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Windows.cs#L105) public void ShowSettings
- [ ] G0217 [L114](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Windows.cs#L114) public void ShowHistory
- [ ] G0218 [L134](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Windows.cs#L134) internal static bool ShouldSuppressTransferToast
- [ ] G0219 [L137](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Windows.cs#L137) internal static bool ShouldSuppressTransferToast
- [ ] G0220 [L139](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Windows.cs#L139) static bool IsForegroundWindow
- [ ] G0221 [L146](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Windows.cs#L146) bool ShowsSendResult
- [ ] G0222 [L149](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Windows.cs#L149) public void ApplyDragFloat
- [ ] G0223 [L169](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Windows.cs#L169) public void ApplyFinderLook
- [ ] G0224 [L186](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Windows.cs#L186) public void RepositionDragFloat
- [ ] G0225 [L188](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Windows.cs#L188) DragFloatWindow EnsureDragFloat
- [ ] G0226 [L200](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Windows.cs#L200) public void StartLookingForFloat
- [ ] G0227 [L210](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Windows.cs#L210) public void NotifyFloatClosed
- [ ] G0228 [L217](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Windows.cs#L217) public bool ApplyHotkey
- [ ] G0229 [L237](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Windows.cs#L237) public void ApplyTheme
- [ ] G0230 [L268](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Windows.cs#L268) public
- [ ] G0231 [L298](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Windows.cs#L298) public void ShowFinder
- [ ] G0232 [L319](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Windows.cs#L319) public void ShowWindow
- [ ] G0233 [L340](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Windows.cs#L340) bool OpenPanel
- [ ] G0234 [L382](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Windows.cs#L382) void BuildPanel
- [ ] G0235 [L391](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Windows.cs#L391) void DropPanel
- [ ] G0236 [L401](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Windows.cs#L401) void TrackPanelVisibility
- [ ] G0237 [L416](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Windows.cs#L416) void WakeOnReturn
- [ ] G0238 [L422](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Windows.cs#L422) void ReportPanelVisibility
- [ ] G0239 [L424](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Windows.cs#L424) static bool Shown
- [ ] G0240 [L428](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Windows.cs#L428) public void WindowClosed
- [ ] G0241 [L432](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Windows.cs#L432) bool HasActiveTransfer
- [ ] G0242 [L439](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Windows.cs#L439) void ReleaseHiddenWindow
- [ ] G0243 [L453](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Windows.cs#L453) public void StopLookingLater
- [ ] G0244 [L472](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.Windows.cs#L472) public void ShowWifi

### 动态绑定 · app/client/App.cs

- [ ] G0245 [L137](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.cs#L137) TaskScheduler.UnobservedTaskException += (_, args) =&gt;
- [ ] G0246 [L153](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.cs#L153) Service.State += o =&gt; Dispatcher.BeginInvoke(() =&gt; OnServiceState(o));
- [ ] G0247 [L154](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.cs#L154) Service.Connected += up =&gt; Dispatcher.BeginInvoke(() =&gt;
- [ ] G0248 [L169](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.cs#L169) Service.Connected += up =&gt; { if (up) Dispatcher.BeginInvoke(ReportPanelVisibility); };
- [ ] G0249 [L171](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.cs#L171) Protocols.Event += (name, o) =&gt; DispatchEngine(o);
- [ ] G0250 [L172](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.cs#L172) Protocols.Event += (name, o) =&gt;
- [ ] G0251 [L179](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.cs#L179) Protocols.Log += EngineLog;
- [ ] G0252 [L180](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.cs#L180) Protocols.Event += (name, data) =&gt;
- [ ] G0253 [L190](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.cs#L190) Plugins.Log += EngineLog;
- [ ] G0254 [L191](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.cs#L191) Plugins.Call += (engine, name, args, seq) =&gt; Dispatcher.BeginInvoke(() =&gt; OnPluginCall(engine, name, args, seq));
- [ ] G0255 [L193](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.cs#L193) foreach (var module in Plugins.Engines) module.Ended += e =&gt; Dispatcher.BeginInvoke(() =&gt; { CloseModuleDialog(e); ClearPluginUi(e); });
- [ ] G0256 [L200](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.cs#L200) System.Net.NetworkInformation.NetworkChange.NetworkAddressChanged += OnQuickShareNetworkChanged;
- [ ] G0257 [L205](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.cs#L205) _wake.AirDropNearby += () =&gt; Dispatcher.BeginInvoke(() =&gt;
- [ ] G0258 [L214](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.cs#L214) watchdog.Tick += (_, _) =&gt; EngineWatchdog();
- [ ] G0259 [L218](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.cs#L218) staleSweep.Tick += (_, _) =&gt; { if (Model.Devices.Any(d =&gt; d.Stale)) SweepStale(); };
- [ ] G0260 [L222](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.cs#L222) updates.Tick += (_, _) =&gt; { updates.Interval = TimeSpan.FromHours(6); _ = CheckForUpdate(false); };
- [ ] G0261 [L265](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.cs#L265) _appleIdTimer.Tick += async (_, _) =&gt;
- [ ] G0262 [L431](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.cs#L431) _moduleNetworkTimer.Tick += (_, _) =&gt;

### 动效调用 · app/client/App.cs

- [ ] G0263 [L146](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.cs#L146) SmoothScroll.Register();

### 逻辑 · app/client/App.cs

- [ ] G0264 [L18](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.cs#L18) public static int Main
- [ ] G0265 [L80](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.cs#L80) static string DescribeArgs
- [ ] G0266 [L118](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.cs#L118) bool IsAirDropRequestId
- [ ] G0267 [L119](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.cs#L119) bool IsAirDropPeer
- [ ] G0268 [L121](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.cs#L121) protected override void OnStartup
- [ ] G0269 [L233](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.cs#L233) public static void StartService
- [ ] G0270 [L244](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.cs#L244) public void ApplyLanguage
- [ ] G0271 [L262](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.cs#L262) void KeepAppleIdFresh
- [ ] G0272 [L289](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.cs#L289) internal void RetryPendingAppleId
- [ ] G0273 [L298](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.cs#L298) public void SetReceive
- [ ] G0274 [L310](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.cs#L310) public void SetDiscoverable
- [ ] G0275 [L320](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.cs#L320) public void ApplyMta
- [ ] G0276 [L342](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.cs#L342) internal void EnableXiaomiShareAfterAccountLogin
- [ ] G0277 [L355](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.cs#L355) void ShowXiaomiSetup
- [ ] G0278 [L377](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.cs#L377) async void FollowClashTun
- [ ] G0279 [L406](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.cs#L406) void OnQuickShareNetworkChanged
- [ ] G0280 [L425](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.cs#L425) void RefreshModulesLater
- [ ] G0281 [L443](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.cs#L443) public void SetRelay
- [ ] G0282 [L451](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.cs#L451) public void SetAutoAccept
- [ ] G0283 [L461](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.cs#L461) public void QuitForRestart
- [ ] G0284 [L463](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.cs#L463) void Quit
- [ ] G0285 [L465](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.cs#L465) async void Quit
- [ ] G0286 [L496](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.cs#L496) async Task ListenForArgs
- [ ] G0287 [L524](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.cs#L524) void HandleArgs
- [ ] G0288 [L560](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.cs#L560) void HandleUri
- [ ] G0289 [L635](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.cs#L635) bool IsAllowedFolderPath
- [ ] G0290 [L645](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.cs#L645) protected override void OnSessionEnding
- [ ] G0291 [L651](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/App.cs#L651) protected override void OnExit

### 逻辑 · app/client/AppleIdSession.cs

- [ ] G0292 [L35](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/AppleIdSession.cs#L35) internal static void SignOut
- [ ] G0293 [L44](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/AppleIdSession.cs#L44) static void StopHelpers
- [ ] G0294 [L66](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/AppleIdSession.cs#L66) static ProcessStartInfo Info
- [ ] G0295 [L97](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/AppleIdSession.cs#L97) internal static string? CleanHeader
- [ ] G0296 [L104](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/AppleIdSession.cs#L104) static void AppendClientLog
- [ ] G0297 [L129](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/AppleIdSession.cs#L129) static string RedactLog
- [ ] G0298 [L143](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/AppleIdSession.cs#L143) internal static void ExportLog
- [ ] G0299 [L158](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/AppleIdSession.cs#L158) internal static async Task&lt;SignInResult&gt; SignIn
- [ ] G0300 [L188](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/AppleIdSession.cs#L188) internal static string? MoveStaleAdi
- [ ] G0301 [L209](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/AppleIdSession.cs#L209) internal static int AdiSelfTest
- [ ] G0302 [L229](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/AppleIdSession.cs#L229) static void AppendNote
- [ ] G0303 [L240](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/AppleIdSession.cs#L240) static async Task&lt;SignInResult&gt; RunSignIn
- [ ] G0304 [L274](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/AppleIdSession.cs#L274) internal static async Task&lt;SignInResult?&gt; ReadSignInEvents
- [ ] G0305 [L308](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/AppleIdSession.cs#L308) internal static SignInResult CompleteSignIn
- [ ] G0306 [L334](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/AppleIdSession.cs#L334) internal static async Task&lt;int&gt; Refresh

### 事件 · app/client/AppleIdWindow.xaml

- [ ] G0307 [L17](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/AppleIdWindow.xaml#L17) Button Close · Click → Cancel_Click
- [ ] G0308 [L50](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/AppleIdWindow.xaml#L50) Button ExportLogButton · Click → ExportLog_Click
- [ ] G0309 [L53](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/AppleIdWindow.xaml#L53) Button {local:T set.cancel} · Click → Cancel_Click
- [ ] G0310 [L54](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/AppleIdWindow.xaml#L54) Button GoButton · Click → Go_Click

### 控件 · app/client/AppleIdWindow.xaml

- [ ] G0311 [L1](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/AppleIdWindow.xaml#L1) Window · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0312 [L17](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/AppleIdWindow.xaml#L17) Button Close · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0313 [L32](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/AppleIdWindow.xaml#L32) StackPanel Credentials · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0314 [L34](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/AppleIdWindow.xaml#L34) TextBox EmailBox · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0315 [L36](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/AppleIdWindow.xaml#L36) PasswordBox PasswordBox · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0316 [L38](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/AppleIdWindow.xaml#L38) StackPanel CodePanel · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0317 [L39](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/AppleIdWindow.xaml#L39) TextBlock CodeHint · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0318 [L40](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/AppleIdWindow.xaml#L40) TextBox CodeBox · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0319 [L42](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/AppleIdWindow.xaml#L42) TextBlock StatusText · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0320 [L43](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/AppleIdWindow.xaml#L43) ProgressBar DownloadBar · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0321 [L50](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/AppleIdWindow.xaml#L50) Button ExportLogButton · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0322 [L53](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/AppleIdWindow.xaml#L53) Button {local:T set.cancel} · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0323 [L54](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/AppleIdWindow.xaml#L54) Button GoButton · 布局、所有可达状态、鼠标与键盘操作

### 逻辑 · app/client/AppleIdWindow.xaml.cs

- [ ] G0324 [L20](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/AppleIdWindow.xaml.cs#L20) public AppleIdWindow
- [ ] G0325 [L29](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/AppleIdWindow.xaml.cs#L29) internal static string ProgressText
- [ ] G0326 [L39](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/AppleIdWindow.xaml.cs#L39) static string Explain
- [ ] G0327 [L48](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/AppleIdWindow.xaml.cs#L48) void Say
- [ ] G0328 [L54](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/AppleIdWindow.xaml.cs#L54) async void Go_Click
- [ ] G0329 [L94](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/AppleIdWindow.xaml.cs#L94) Say
- [ ] G0330 [L147](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/AppleIdWindow.xaml.cs#L147) void ExportLog_Click
- [ ] G0331 [L168](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/AppleIdWindow.xaml.cs#L168) void Cancel_Click
- [ ] G0332 [L170](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/AppleIdWindow.xaml.cs#L170) protected override void OnClosing

### 逻辑 · app/client/CatMark.cs

- [ ] G0333 [L24](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/CatMark.cs#L24) static SvgAsset LoadSvg
- [ ] G0334 [L56](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/CatMark.cs#L56) Attr
- [ ] G0335 [L59](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/CatMark.cs#L59) Attr
- [ ] G0336 [L72](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/CatMark.cs#L72) static double Attr
- [ ] G0337 [L75](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/CatMark.cs#L75) static double ParseDouble
- [ ] G0338 [L78](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/CatMark.cs#L78) static Brush FrozenBrush
- [ ] G0339 [L86](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/CatMark.cs#L86) protected override void OnRender

### 逻辑 · app/client/ClipboardData.cs

- [ ] G0340 [L26](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ClipboardData.cs#L26) public static bool CanPaste
- [ ] G0341 [L37](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ClipboardData.cs#L37) public static string[] ExtractClipboard
- [ ] G0342 [L51](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ClipboardData.cs#L51) internal static string[] ExtractClipboardData
- [ ] G0343 [L89](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ClipboardData.cs#L89) static byte[]? ReadBytes
- [ ] G0344 [L113](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ClipboardData.cs#L113) static byte[]? EncodePng
- [ ] G0345 [L126](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ClipboardData.cs#L126) static BitmapSource RepairClipboardBitmapAlpha
- [ ] G0346 [L153](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ClipboardData.cs#L153) static string FirstNonEmptyLine
- [ ] G0347 [L164](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ClipboardData.cs#L164) public static int SelfTest
- [ ] G0348 [L213](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ClipboardData.cs#L213) CheckBitmapPaste
- [ ] G0349 [L215](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ClipboardData.cs#L215) CheckBitmapPaste
- [ ] G0350 [L218](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ClipboardData.cs#L218) CheckBitmapPaste
- [ ] G0351 [L220](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ClipboardData.cs#L220) CheckBitmapPaste
- [ ] G0352 [L227](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ClipboardData.cs#L227) static void CheckBitmapPaste

### 事件 · app/client/ConfirmWindow.xaml

- [ ] G0353 [L1](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ConfirmWindow.xaml#L1) Window · KeyDown → Window_KeyDown
- [ ] G0354 [L47](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ConfirmWindow.xaml#L47) StackPanel · MouseLeftButtonDown → HeaderDrag
- [ ] G0355 [L58](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ConfirmWindow.xaml#L58) Button {local:T send.close} · Click → Close_Click
- [ ] G0356 [L97](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ConfirmWindow.xaml#L97) Button CancelButton · Click → Close_Click
- [ ] G0357 [L99](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ConfirmWindow.xaml#L99) Button ConfirmButton · Click → Confirm_Click

### 控件 · app/client/ConfirmWindow.xaml

- [ ] G0358 [L1](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ConfirmWindow.xaml#L1) Window · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0359 [L16](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ConfirmWindow.xaml#L16) Border Card · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0360 [L20](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ConfirmWindow.xaml#L20) DropShadowEffect CardShadow · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0361 [L24](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ConfirmWindow.xaml#L24) RowDefinition TopAccentRow · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0362 [L30](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ConfirmWindow.xaml#L30) Border TopAccentBar · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0363 [L49](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ConfirmWindow.xaml#L49) Border PillBadge · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0364 [L52](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ConfirmWindow.xaml#L52) TextBlock PillText · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0365 [L55](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ConfirmWindow.xaml#L55) TextBlock TitleText · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0366 [L58](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ConfirmWindow.xaml#L58) Button {local:T send.close} · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0367 [L77](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ConfirmWindow.xaml#L77) Path WarnTriangle · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0368 [L79](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ConfirmWindow.xaml#L79) Rectangle BangStem · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0369 [L81](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ConfirmWindow.xaml#L81) Ellipse BangDot · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0370 [L87](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ConfirmWindow.xaml#L87) TextBlock LeadText · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0371 [L88](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ConfirmWindow.xaml#L88) TextBlock BodyText · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0372 [L97](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ConfirmWindow.xaml#L97) Button CancelButton · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0373 [L99](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ConfirmWindow.xaml#L99) Button ConfirmButton · 布局、所有可达状态、鼠标与键盘操作

### 逻辑 · app/client/ConfirmWindow.xaml.cs

- [ ] G0374 [L20](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ConfirmWindow.xaml.cs#L20) public ConfirmWindow
- [ ] G0375 [L47](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ConfirmWindow.xaml.cs#L47) public void RefreshThemeVisuals
- [ ] G0376 [L61](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ConfirmWindow.xaml.cs#L61) internal static bool Show
- [ ] G0377 [L73](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ConfirmWindow.xaml.cs#L73) void ClampToOwnerScreen
- [ ] G0378 [L86](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ConfirmWindow.xaml.cs#L86) void HeaderDrag
- [ ] G0379 [L93](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ConfirmWindow.xaml.cs#L93) void Confirm_Click
- [ ] G0380 [L95](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ConfirmWindow.xaml.cs#L95) void Close_Click
- [ ] G0381 [L97](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ConfirmWindow.xaml.cs#L97) void Window_KeyDown

### 逻辑 · app/client/DefaultTarget.cs

- [ ] G0382 [L9](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DefaultTarget.cs#L9) public sealed record DefaultTarget
- [ ] G0383 [L18](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DefaultTarget.cs#L18) public string Serialize
- [ ] G0384 [L20](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DefaultTarget.cs#L20) public static DefaultTarget? Parse
- [ ] G0385 [L29](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DefaultTarget.cs#L29) public static DefaultTarget FromDevice
- [ ] G0386 [L32](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DefaultTarget.cs#L32) public bool Same
- [ ] G0387 [L36](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DefaultTarget.cs#L36) public bool Matches
- [ ] G0388 [L40](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DefaultTarget.cs#L40) public static string ProtocolLabel
- [ ] G0389 [L54](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DefaultTarget.cs#L54) public static List&lt;DefaultTarget&gt; Load
- [ ] G0390 [L66](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DefaultTarget.cs#L66) public static List&lt;string&gt; Save
- [ ] G0391 [L74](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DefaultTarget.cs#L74) public static bool Contains
- [ ] G0392 [L78](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DefaultTarget.cs#L78) public static bool Toggle
- [ ] G0393 [L88](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DefaultTarget.cs#L88) public static bool Add
- [ ] G0394 [L95](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DefaultTarget.cs#L95) public static bool Remove
- [ ] G0395 [L104](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DefaultTarget.cs#L104) public static string ProtocolBlockedReason
- [ ] G0396 [L147](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DefaultTarget.cs#L147) public void Reset
- [ ] G0397 [L162](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DefaultTarget.cs#L162) public void Start
- [ ] G0398 [L172](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DefaultTarget.cs#L172) public void StopWaiting
- [ ] G0399 [L179](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DefaultTarget.cs#L179) public int RemainingSeconds
- [ ] G0400 [L190](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DefaultTarget.cs#L190) public List&lt;Device&gt; Poll
- [ ] G0401 [L244](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DefaultTarget.cs#L244) public void ObserveDevices
- [ ] G0402 [L268](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DefaultTarget.cs#L268) public bool IsAllSucceeded

### 逻辑 · app/client/DeviceRoster.cs

- [ ] G0403 [L16](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DeviceRoster.cs#L16) public static string ProtocolOf
- [ ] G0404 [L31](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DeviceRoster.cs#L31) public static void Attach
- [ ] G0405 [L63](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DeviceRoster.cs#L63) public static Device? Adopt
- [ ] G0406 [L85](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DeviceRoster.cs#L85) public static bool SamePeer
- [ ] G0407 [L90](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DeviceRoster.cs#L90) static bool SameProtocol
- [ ] G0408 [L92](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DeviceRoster.cs#L92) static string Family
- [ ] G0409 [L96](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DeviceRoster.cs#L96) static Device? Find
- [ ] G0410 [L112](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DeviceRoster.cs#L112) static bool Belongs
- [ ] G0411 [L122](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DeviceRoster.cs#L122) public static bool SameAddress
- [ ] G0412 [L128](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DeviceRoster.cs#L128) static string Canonical

### 事件 · app/client/DragFloatWindow.xaml

- [ ] G0413 [L114](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L114) Border tile · DragEnter → ExpandTile_DragEnter
- [ ] G0414 [L114](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L114) Border tile · DragOver → ExpandTile_DragOver
- [ ] G0415 [L114](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L114) Border tile · DragLeave → ExpandTile_DragLeave
- [ ] G0416 [L114](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L114) Border tile · Drop → ExpandTile_Drop
- [ ] G0417 [L114](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L114) Border tile · MouseLeftButtonUp → ExpandTile_Click
- [ ] G0418 [L114](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L114) Border tile · MouseRightButtonUp → DeviceTile_RightClick
- [ ] G0419 [L159](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L159) Border tile · MouseLeftButtonUp → StagedTile_Click
- [ ] G0420 [L159](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L159) Border tile · MouseRightButtonUp → DeviceTile_RightClick
- [ ] G0421 [L267](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L267) Border PillPanel · MouseLeftButtonDown → Pill_MouseDown
- [ ] G0422 [L267](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L267) Border PillPanel · MouseMove → Pill_MouseMove
- [ ] G0423 [L267](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L267) Border PillPanel · MouseLeftButtonUp → Pill_Click
- [ ] G0424 [L267](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L267) Border PillPanel · DragEnter → Pill_DragEnter
- [ ] G0425 [L267](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L267) Border PillPanel · DragOver → Pill_DragOver
- [ ] G0426 [L267](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L267) Border PillPanel · DragLeave → Pill_DragLeave
- [ ] G0427 [L267](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L267) Border PillPanel · Drop → Pill_Drop
- [ ] G0428 [L310](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L310) Border CardPanel · DragEnter → Card_DragEnter
- [ ] G0429 [L310](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L310) Border CardPanel · DragOver → Card_DragOver
- [ ] G0430 [L310](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L310) Border CardPanel · DragLeave → Card_DragLeave
- [ ] G0431 [L310](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L310) Border CardPanel · Drop → Card_Drop
- [ ] G0432 [L318](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L318) Border · MouseLeftButtonDown → Header_MouseDown
- [ ] G0433 [L327](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L327) Button PinButton · Click → Pin_Click
- [ ] G0434 [L340](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L340) Button {local:T main.settings} · Click → Settings_Click
- [ ] G0435 [L344](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L344) Button Close · Click → Close_Click
- [ ] G0436 [L396](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L396) Grid StageDropZone · DragEnter → StageZone_DragEnter
- [ ] G0437 [L396](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L396) Grid StageDropZone · DragOver → StageZone_DragOver
- [ ] G0438 [L396](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L396) Grid StageDropZone · DragLeave → StageZone_DragLeave
- [ ] G0439 [L396](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L396) Grid StageDropZone · Drop → StageZone_Drop
- [ ] G0440 [L396](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L396) Grid StageDropZone · MouseLeftButtonUp → StageZone_Click
- [ ] G0441 [L431](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L431) Button {local:T drag.goSettings} · Click → Settings_Click
- [ ] G0442 [L451](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L451) Button {local:T drag.add} · Click → AddFiles_Click
- [ ] G0443 [L453](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L453) Button {local:T send.clear} · Click → ClearFiles_Click
- [ ] G0444 [L456](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L456) Grid · MouseLeftButtonUp → ToggleChips_Click
- [ ] G0445 [L485](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L485) Button Remove · Click → RemoveStagedFile_Click
- [ ] G0446 [L511](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L511) Button StripInvalidButton · Click → StripInvalid_Click
- [ ] G0447 [L524](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L524) Button DefaultAutoAction · Click → DefaultAutoAction_Click
- [ ] G0448 [L535](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L535) Button SelectAllButton · Click → SelectAll_Click
- [ ] G0449 [L549](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L549) ScrollViewer StagedDeviceScroll · VerticalScrollBarVisibility → Auto
- [ ] G0450 [L571](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L571) Button StagedEmptyAction · Click → EmptyAction_Click
- [ ] G0451 [L581](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L581) Button PrimarySendButton · Click → PrimarySend_Click
- [ ] G0452 [L583](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L583) Button {local:T send.more} · Click → OpenMain_Click

### 控件 · app/client/DragFloatWindow.xaml

- [ ] G0453 [L1](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L1) Window · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0454 [L24](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L24) Border hoverBg · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0455 [L25](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L25) Border b · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0456 [L54](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L54) BeginStoryboard spin · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0457 [L114](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L114) Border tile · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0458 [L122](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L122) Ellipse disc · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0459 [L123](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L123) TextBlock glyph · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0460 [L128](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L128) TextBlock defaultStar · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0461 [L132](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L132) TextBlock sub · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0462 [L159](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L159) Border tile · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0463 [L164](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L164) Ellipse disc · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0464 [L165](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L165) Ellipse outcomeRing · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0465 [L169](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L169) local:ProgressRing sendRing · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0466 [L170](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L170) TextBlock glyph · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0467 [L177](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L177) Border checkBox · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0468 [L179](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L179) TextBlock checkTick · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0469 [L183](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L183) Border retryBadge · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0470 [L185](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L185) TextBlock retryText · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0471 [L188](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L188) TextBlock defaultStar · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0472 [L259](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L259) Grid Root · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0473 [L260](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L260) Grid MotionHost · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0474 [L262](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L262) Grid PillHost · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0475 [L263](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L263) Border PillMangaStep · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0476 [L267](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L267) Border PillPanel · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0477 [L273](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L273) DropShadowEffect PillShadow · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0478 [L284](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L284) Border PillHotOverlay · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0479 [L288](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L288) Ellipse PillIconDisc · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0480 [L289](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L289) local:AirDropMark PillAirMark · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0481 [L292](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L292) TextBlock PillTitleText · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0482 [L294](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L294) Border PillBadge · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0483 [L297](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L297) TextBlock PillBadgeText · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0484 [L305](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L305) Grid CardHost · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0485 [L306](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L306) Border CardMangaStep · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0486 [L310](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L310) Border CardPanel · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0487 [L315](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L315) DropShadowEffect CardShadow · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0488 [L323](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L323) Border PinMangaStep · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0489 [L327](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L327) Button PinButton · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0490 [L330](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L330) TextBlock PinGlyph · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0491 [L331](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L331) Viewbox PinnedIcon · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0492 [L340](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L340) Button {local:T main.settings} · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0493 [L344](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L344) Button Close · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0494 [L349](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L349) local:AirDropMark CardAirMark · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0495 [L352](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L352) Border AppendHintBadge · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0496 [L364](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L364) StackPanel ExpandBody · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0497 [L367](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L367) TextBlock ExpandCountText · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0498 [L375](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L375) ItemsControl ExpandDeviceList · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0499 [L381](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L381) Border ExpandEmptyCard · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0500 [L383](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L383) Grid ExpandSpinnerHost · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0501 [L384](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L384) Ellipse ExpandSpinner · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0502 [L389](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L389) TextBlock ExpandEmptyTitle · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0503 [L390](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L390) TextBlock ExpandEmptySub · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0504 [L396](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L396) Grid StageDropZone · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0505 [L400](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L400) Rectangle StageDropOutline · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0506 [L420](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L420) TextBlock StageDropTitle · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0507 [L431](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L431) Button {local:T drag.goSettings} · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0508 [L440](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L440) StackPanel StagedBody · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0509 [L451](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L451) Button {local:T drag.add} · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0510 [L453](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L453) Button {local:T send.clear} · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0511 [L460](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L460) TextBlock StagedGlyph · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0512 [L464](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L464) TextBlock StagedSummaryText · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0513 [L465](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L465) TextBlock StagedMetaText · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0514 [L472](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L472) Border StagedChipsHost · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0515 [L474](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L474) ItemsControl StagedChipsList · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0516 [L480](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L480) Border chip · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0517 [L483](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L483) TextBlock chipName · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0518 [L485](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L485) Button Remove · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0519 [L507](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L507) Border StagedWarningBanner · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0520 [L511](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L511) Button StripInvalidButton · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0521 [L514](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L514) TextBlock StagedWarningText · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0522 [L520](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L520) Border DefaultAutoBanner · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0523 [L524](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L524) Button DefaultAutoAction · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0524 [L526](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L526) TextBlock DefaultAutoIcon · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0525 [L528](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L528) TextBlock DefaultAutoText · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0526 [L535](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L535) Button SelectAllButton · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0527 [L543](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L543) TextBlock SelectedCountText · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0528 [L549](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L549) ScrollViewer StagedDeviceScroll · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0529 [L550](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L550) ItemsControl StagedDeviceList · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0530 [L558](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L558) Border StagedEmptyCard · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0531 [L560](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L560) TextBlock StagedEmptyGlyph · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0532 [L562](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L562) Grid StagedSpinnerHost · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0533 [L563](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L563) Ellipse StagedSpinner · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0534 [L568](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L568) TextBlock StagedEmptyTitle · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0535 [L569](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L569) TextBlock StagedEmptySub · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0536 [L571](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L571) Button StagedEmptyAction · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0537 [L581](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L581) Button PrimarySendButton · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0538 [L583](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L583) Button {local:T send.more} · 布局、所有可达状态、鼠标与键盘操作

### 样式动效 · app/client/DragFloatWindow.xaml

- [ ] G0539 [L30](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L30) &lt;ControlTemplate.Triggers&gt;
- [ ] G0540 [L31](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L31) &lt;Trigger Property=&quot;IsMouseOver&quot; Value=&quot;True&quot;&gt;
- [ ] G0541 [L32](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L32) &lt;Trigger Property=&quot;IsPressed&quot; Value=&quot;True&quot;&gt;
- [ ] G0542 [L33](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L33) &lt;Trigger Property=&quot;IsKeyboardFocused&quot; Value=&quot;True&quot;&gt;
- [ ] G0543 [L50](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L50) &lt;Style.Triggers&gt;
- [ ] G0544 [L51](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L51) &lt;DataTrigger Binding=&quot;{Binding State}&quot; Value=&quot;asking&quot;&gt;
- [ ] G0545 [L53](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L53) &lt;DataTrigger.EnterActions&gt;
- [ ] G0546 [L54](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L54) &lt;BeginStoryboard x:Name=&quot;spin&quot;&gt;
- [ ] G0547 [L55](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L55) &lt;Storyboard&gt;
- [ ] G0548 [L56](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L56) &lt;DoubleAnimation Storyboard.TargetProperty=&quot;(UIElement.RenderTransform).(RotateTransform.Angle)&quot; From=
- [ ] G0549 [L61](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L61) &lt;DataTrigger.ExitActions&gt;
- [ ] G0550 [L61](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L61) &lt;StopStoryboard BeginStoryboardName=&quot;spin&quot;/&gt;
- [ ] G0551 [L71](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L71) &lt;Style.Triggers&gt;
- [ ] G0552 [L72](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L72) &lt;DataTrigger Binding=&quot;{Binding State}&quot; Value=&quot;sending&quot;&gt;
- [ ] G0553 [L73](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L73) &lt;DataTrigger Binding=&quot;{Binding State}&quot; Value=&quot;finishing&quot;&gt;
- [ ] G0554 [L74](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L74) &lt;DataTrigger Binding=&quot;{Binding ConfirmCancel}&quot; Value=&quot;True&quot;&gt;
- [ ] G0555 [L82](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L82) &lt;Style.Triggers&gt;
- [ ] G0556 [L83](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L83) &lt;DataTrigger Binding=&quot;{Binding IsDragHot}&quot; Value=&quot;True&quot;&gt;
- [ ] G0557 [L94](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L94) &lt;Style.Triggers&gt;
- [ ] G0558 [L95](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L95) &lt;DataTrigger Binding=&quot;{Binding State}&quot; Value=&quot;asking&quot;&gt;
- [ ] G0559 [L96](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L96) &lt;DataTrigger Binding=&quot;{Binding State}&quot; Value=&quot;sending&quot;&gt;
- [ ] G0560 [L97](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L97) &lt;DataTrigger Binding=&quot;{Binding State}&quot; Value=&quot;finishing&quot;&gt;
- [ ] G0561 [L98](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L98) &lt;DataTrigger Binding=&quot;{Binding IsBatchSent}&quot; Value=&quot;True&quot;&gt;
- [ ] G0562 [L99](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L99) &lt;DataTrigger Binding=&quot;{Binding State}&quot; Value=&quot;declined&quot;&gt;
- [ ] G0563 [L100](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L100) &lt;DataTrigger Binding=&quot;{Binding State}&quot; Value=&quot;failed&quot;&gt;
- [ ] G0564 [L101](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L101) &lt;DataTrigger Binding=&quot;{Binding ConfirmCancel}&quot; Value=&quot;True&quot;&gt;
- [ ] G0565 [L137](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L137) &lt;DataTemplate.Triggers&gt;
- [ ] G0566 [L138](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L138) &lt;DataTrigger Binding=&quot;{Binding IsDefault}&quot; Value=&quot;True&quot;&gt;
- [ ] G0567 [L141](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L141) &lt;Trigger SourceName=&quot;tile&quot; Property=&quot;IsMouseOver&quot; Value=&quot;True&quot;&gt;
- [ ] G0568 [L144](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L144) &lt;DataTrigger Binding=&quot;{Binding IsDragHot}&quot; Value=&quot;True&quot;&gt;
- [ ] G0569 [L199](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L199) &lt;DataTemplate.Triggers&gt;
- [ ] G0570 [L200](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L200) &lt;DataTrigger Binding=&quot;{Binding IsDefault}&quot; Value=&quot;True&quot;&gt;
- [ ] G0571 [L203](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L203) &lt;Trigger SourceName=&quot;tile&quot; Property=&quot;IsMouseOver&quot; Value=&quot;True&quot;&gt;
- [ ] G0572 [L206](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L206) &lt;MultiDataTrigger&gt;
- [ ] G0573 [L207](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L207) &lt;MultiDataTrigger.Conditions&gt;
- [ ] G0574 [L217](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L217) &lt;DataTrigger Binding=&quot;{Binding IsBusy}&quot; Value=&quot;True&quot;&gt;
- [ ] G0575 [L221](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L221) &lt;DataTrigger Binding=&quot;{Binding IsBatchSent}&quot; Value=&quot;True&quot;&gt;
- [ ] G0576 [L230](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L230) &lt;DataTrigger Binding=&quot;{Binding State}&quot; Value=&quot;declined&quot;&gt;
- [ ] G0577 [L237](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L237) &lt;DataTrigger Binding=&quot;{Binding State}&quot; Value=&quot;failed&quot;&gt;
- [ ] G0578 [L247](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L247) &lt;DataTrigger Binding=&quot;{Binding ConfirmCancel}&quot; Value=&quot;True&quot;&gt;
- [ ] G0579 [L491](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L491) &lt;DataTemplate.Triggers&gt;
- [ ] G0580 [L492](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml#L492) &lt;DataTrigger Binding=&quot;{Binding Invalid}&quot; Value=&quot;True&quot;&gt;

### 动态绑定 · app/client/DragFloatWindow.xaml.cs

- [ ] G0581 [L30](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L30) Device.PropertyChanged += OnDeviceChanged;
- [ ] G0582 [L188](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L188) _hoverExpandTimer.Tick += (_, _) =&gt;
- [ ] G0583 [L193](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L193) _leaveTimer.Tick += (_, _) =&gt;
- [ ] G0584 [L200](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L200) _dragEndTimer.Tick += (_, _) =&gt;
- [ ] G0585 [L206](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L206) _autoCloseTimer.Tick += (_, _) =&gt;
- [ ] G0586 [L212](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L212) _armTimer.Tick += (_, _) =&gt; DisarmCancel();
- [ ] G0587 [L213](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L213) _defaultWaitTimer.Tick += (_, _) =&gt; PollDefaultAutoSend();
- [ ] G0588 [L471](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L471) A.Model.Devices.CollectionChanged += OnDevicesChanged;
- [ ] G0589 [L472](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L472) A.Model.PropertyChanged += OnModelChanged;
- [ ] G0590 [L473](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L473) A.DefaultTargetsChanged += OnDefaultTargetsChanged;
- [ ] G0591 [L531](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L531) t.PropertyChanged += OnTargetChanged;

### 动效调用 · app/client/DragFloatWindow.xaml.cs

- [ ] G0592 [L12](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L12) using System.Windows.Media.Animation;
- [ ] G0593 [L303](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L303) Motion.FadeOut(MotionHost, SlideOffset(12), ShutImmediate, 150);
- [ ] G0594 [L373](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L373) Motion.FadeIn(MotionHost, SlideOffset(10), 180);
- [ ] G0595 [L392](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L392) Motion.FadeIn(CardHost, 8, 170);
- [ ] G0596 [L935](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L935) turn.BeginAnimation(RotateTransform.AngleProperty, on &amp;&amp; !Motion.Reduced
- [ ] G0597 [L936](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L936) ? new DoubleAnimation(0, 360, TimeSpan.FromSeconds(1.5)) { RepeatBehavior = RepeatBehavior.Forever }

### 逻辑 · app/client/DragFloatWindow.xaml.cs

- [ ] G0598 [L27](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L27) public FloatTarget
- [ ] G0599 [L99](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L99) void OnDeviceChanged
- [ ] G0600 [L123](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L123) public void Dispose
- [ ] G0601 [L178](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L178) public bool ShowsSendTo
- [ ] G0602 [L180](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L180) public DragFloatWindow
- [ ] G0603 [L244](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L244) public void ShowPeek
- [ ] G0604 [L264](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L264) public void OnGlobalDragEnded
- [ ] G0605 [L281](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L281) public void ShutImmediate
- [ ] G0606 [L300](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L300) void ShutAnimated
- [ ] G0607 [L307](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L307) public void ApplyDockFromSettings
- [ ] G0608 [L315](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L315) public void RefreshThemeVisuals
- [ ] G0609 [L330](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L330) public static DragFloatWindow ForSnapshot
- [ ] G0610 [L361](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L361) void EnterPill
- [ ] G0611 [L381](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L381) void EnterExpand
- [ ] G0612 [L397](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L397) void EnterStaged
- [ ] G0613 [L417](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L417) void ApplyStageVisuals
- [ ] G0614 [L433](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L433) internal static bool ShouldBeTopmost
- [ ] G0615 [L436](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L436) void ApplyTopmost
- [ ] G0616 [L443](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L443) IntPtr WndProc
- [ ] G0617 [L450](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L450) void Reposition
- [ ] G0618 [L457](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L457) static double SlideOffset
- [ ] G0619 [L467](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L467) void SubscribeModel
- [ ] G0620 [L476](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L476) void UnsubscribeModel
- [ ] G0621 [L485](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L485) void OnDefaultTargetsChanged
- [ ] G0622 [L491](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L491) void OnDevicesChanged
- [ ] G0623 [L503](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L503) void OnModelChanged
- [ ] G0624 [L506](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L506) or nameof
- [ ] G0625 [L507](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L507) or nameof
- [ ] G0626 [L513](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L513) void SyncTargets
- [ ] G0627 [L547](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L547) void ClearTargets
- [ ] G0628 [L558](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L558) void OnTargetChanged
- [ ] G0629 [L561](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L561) or nameof
- [ ] G0630 [L562](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L562) or nameof
- [ ] G0631 [L569](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L569) void AutoPreselectSingleTarget
- [ ] G0632 [L584](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L584) void RefreshAllUi
- [ ] G0633 [L591](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L591) void RefreshPillUi
- [ ] G0634 [L621](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L621) void RefreshExpandUi
- [ ] G0635 [L659](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L659) void RefreshStagedUi
- [ ] G0636 [L748](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L748) SpinWaiting
- [ ] G0637 [L801](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L801) void BeginDefaultAutoSend
- [ ] G0638 [L817](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L817) void PollDefaultAutoSend
- [ ] G0639 [L840](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L840) void RefreshDefaultAutoBanner
- [ ] G0640 [L889](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L889) void DefaultAutoAction_Click
- [ ] G0641 [L904](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L904) void DeviceTile_RightClick
- [ ] G0642 [L913](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L913) static bool IsAirBlocked
- [ ] G0643 [L920](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L920) static
- [ ] G0644 [L928](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L928) void SpinWaiting
- [ ] G0645 [L943](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L943) void Pill_DragEnter
- [ ] G0646 [L959](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L959) void Pill_DragOver
- [ ] G0647 [L965](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L965) void Pill_DragLeave
- [ ] G0648 [L971](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L971) void Pill_Drop
- [ ] G0649 [L990](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L990) void Pill_MouseDown
- [ ] G0650 [L998](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L998) void Pill_MouseMove
- [ ] G0651 [L1008](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L1008) void Pill_Click
- [ ] G0652 [L1015](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L1015) void Card_DragEnter
- [ ] G0653 [L1024](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L1024) void Card_DragOver
- [ ] G0654 [L1031](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L1031) void Card_DragLeave
- [ ] G0655 [L1041](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L1041) void Card_Drop
- [ ] G0656 [L1063](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L1063) void ExpandTile_DragEnter
- [ ] G0657 [L1072](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L1072) void ExpandTile_DragOver
- [ ] G0658 [L1080](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L1080) void ExpandTile_DragLeave
- [ ] G0659 [L1085](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L1085) void ExpandTile_Drop
- [ ] G0660 [L1102](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L1102) void ExpandTile_Click
- [ ] G0661 [L1109](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L1109) void StageZone_DragEnter
- [ ] G0662 [L1118](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L1118) void StageZone_DragOver
- [ ] G0663 [L1125](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L1125) void StageZone_DragLeave
- [ ] G0664 [L1127](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L1127) void StageZone_Drop
- [ ] G0665 [L1138](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L1138) void StageZone_Click
- [ ] G0666 [L1148](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L1148) void StagedTile_Click
- [ ] G0667 [L1190](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L1190) void SelectAll_Click
- [ ] G0668 [L1198](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L1198) void PrimarySend_Click
- [ ] G0669 [L1217](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L1217) void DispatchTo
- [ ] G0670 [L1231](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L1231) void ToggleChips_Click
- [ ] G0671 [L1237](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L1237) void AddFiles_Click
- [ ] G0672 [L1245](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L1245) void ClearFiles_Click
- [ ] G0673 [L1257](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L1257) void RemoveStagedFile_Click
- [ ] G0674 [L1266](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L1266) void StripInvalid_Click
- [ ] G0675 [L1274](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L1274) void EmptyAction_Click
- [ ] G0676 [L1286](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L1286) void OpenMain_Click
- [ ] G0677 [L1297](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L1297) void Pin_Click
- [ ] G0678 [L1312](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L1312) void Settings_Click
- [ ] G0679 [L1313](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L1313) void Close_Click
- [ ] G0680 [L1315](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L1315) void Header_MouseDown
- [ ] G0681 [L1322](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L1322) void BeginRepositionDrag
- [ ] G0682 [L1346](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L1346) void OnPreviewKeyDown
- [ ] G0683 [L1372](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L1372) void SetStagedFiles
- [ ] G0684 [L1388](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L1388) void RebuildStagedItems
- [ ] G0685 [L1395](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L1395) static bool IsInvalidPath
- [ ] G0686 [L1398](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L1398) void SetPillHighlight
- [ ] G0687 [L1411](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L1411) void SetStageZoneHighlight
- [ ] G0688 [L1419](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L1419) void UpdatePinVisual
- [ ] G0689 [L1445](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L1445) void ArmCancel
- [ ] G0690 [L1454](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L1454) void DisarmCancel
- [ ] G0691 [L1462](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L1462) bool IsBatchCompletelySent
- [ ] G0692 [L1472](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L1472) void CheckAutoDismiss
- [ ] G0693 [L1489](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L1489) bool IsCursorInsideWindow
- [ ] G0694 [L1498](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L1498) void StopAllTimers
- [ ] G0695 [L1508](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L1508) static bool HasDropPayload
- [ ] G0696 [L1510](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L1510) internal static string[] ExtractDropItems
- [ ] G0697 [L1512](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L1512) static long SumFileBytes
- [ ] G0698 [L1523](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L1523) static string FormatSize
- [ ] G0699 [L1528](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragFloatWindow.xaml.cs#L1528) static T? FindAncestor&lt;T&gt;

### 动态绑定 · app/client/DragWatcher.cs

- [ ] G0700 [L103](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragWatcher.cs#L103) _watchTimer.Tick += OnWatchTick;

### 逻辑 · app/client/DragWatcher.cs

- [ ] G0701 [L32](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragWatcher.cs#L32) static extern IntPtr SetWinEventHook
- [ ] G0702 [L97](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragWatcher.cs#L97) public DragWatcher
- [ ] G0703 [L108](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragWatcher.cs#L108) SetWinEventHook
- [ ] G0704 [L109](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragWatcher.cs#L109) SetWinEventHook
- [ ] G0705 [L110](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragWatcher.cs#L110) SetWinEventHook
- [ ] G0706 [L114](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragWatcher.cs#L114) void OnWinEvent
- [ ] G0707 [L155](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragWatcher.cs#L155) bool MovingWindow
- [ ] G0708 [L161](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragWatcher.cs#L161) void BeginCandidate
- [ ] G0709 [L170](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragWatcher.cs#L170) void ActivateDrag
- [ ] G0710 [L179](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragWatcher.cs#L179) void CancelPending
- [ ] G0711 [L185](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragWatcher.cs#L185) void OnWatchTick
- [ ] G0712 [L227](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragWatcher.cs#L227) bool IsSuppressed
- [ ] G0713 [L250](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragWatcher.cs#L250) static bool HasVisibleSysDragImage
- [ ] G0714 [L256](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragWatcher.cs#L256) static bool IsOleCaptureActive
- [ ] G0715 [L267](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragWatcher.cs#L267) static bool HasOleCaptureOnThread
- [ ] G0716 [L275](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragWatcher.cs#L275) static string ClassNameOf
- [ ] G0717 [L282](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragWatcher.cs#L282) internal static bool IsDragImageClass
- [ ] G0718 [L285](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragWatcher.cs#L285) internal static bool IsOleCaptureClass
- [ ] G0719 [L290](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragWatcher.cs#L290) internal static bool IsSuppressedNotificationState
- [ ] G0720 [L295](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragWatcher.cs#L295) internal static bool IsShellWindowClass
- [ ] G0721 [L298](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DragWatcher.cs#L298) public void Dispose

### 逻辑 · app/client/DropData.cs

- [ ] G0722 [L48](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DropData.cs#L48) public static bool CanDrop
- [ ] G0723 [L59](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DropData.cs#L59) public static string[] ExtractForSend
- [ ] G0724 [L68](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DropData.cs#L68) static string[] ExtractDropped
- [ ] G0725 [L87](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DropData.cs#L87) static string[] GetFileDrop
- [ ] G0726 [L131](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DropData.cs#L131) static string[] ExtractVirtualFiles
- [ ] G0727 [L147](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DropData.cs#L147) static byte[]? ReadVirtualContent
- [ ] G0728 [L177](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DropData.cs#L177) static byte[]? ReadComStream
- [ ] G0729 [L203](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DropData.cs#L203) static byte[]? ReadHGlobal
- [ ] G0730 [L218](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DropData.cs#L218) static string? ExtractUrl
- [ ] G0731 [L249](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DropData.cs#L249) static byte[]? ReadSmallBytes
- [ ] G0732 [L273](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DropData.cs#L273) public static int SelfTest
- [ ] G0733 [L275](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/DropData.cs#L275) static MemoryStream DescriptorStream

### 逻辑 · app/client/FileTimestampsExif.cs

- [ ] G0734 [L16](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/FileTimestampsExif.cs#L16) internal static void Register
- [ ] G0735 [L22](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/FileTimestampsExif.cs#L22) static DateTime? TryReadImageCaptureUtc
- [ ] G0736 [L58](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/FileTimestampsExif.cs#L58) static string? TryQueryString

### 事件 · app/client/FinderWindow.xaml

- [ ] G0737 [L1](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/FinderWindow.xaml#L1) Window · PreviewDragEnter → Window_PreviewDragEnter
- [ ] G0738 [L1](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/FinderWindow.xaml#L1) Window · PreviewDragOver → Window_PreviewDragOver
- [ ] G0739 [L1](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/FinderWindow.xaml#L1) Window · PreviewDrop → Window_PreviewDrop
- [ ] G0740 [L50](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/FinderWindow.xaml#L50) Button CloseLight · Click → CloseLight_Click
- [ ] G0741 [L52](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/FinderWindow.xaml#L52) Button MinLight · Click → MinLight_Click
- [ ] G0742 [L54](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/FinderWindow.xaml#L54) Button ZoomLight · Click → ZoomLight_Click
- [ ] G0743 [L61](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/FinderWindow.xaml#L61) Button SendMenuButton · Click → SendMenu_Click
- [ ] G0744 [L67](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/FinderWindow.xaml#L67) Button ClearStagedButton · Click → ClearStaged_Click
- [ ] G0745 [L84](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/FinderWindow.xaml#L84) Button SettingsButton · Click → Settings_Click

### 控件 · app/client/FinderWindow.xaml

- [ ] G0746 [L1](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/FinderWindow.xaml#L1) Window · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0747 [L23](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/FinderWindow.xaml#L23) Ellipse dot · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0748 [L24](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/FinderWindow.xaml#L24) TextBlock glyph · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0749 [L50](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/FinderWindow.xaml#L50) Button CloseLight · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0750 [L52](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/FinderWindow.xaml#L52) Button MinLight · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0751 [L54](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/FinderWindow.xaml#L54) Button ZoomLight · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0752 [L61](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/FinderWindow.xaml#L61) Button SendMenuButton · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0753 [L67](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/FinderWindow.xaml#L67) Button ClearStagedButton · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0754 [L72](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/FinderWindow.xaml#L72) Border SendCountBadge · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0755 [L74](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/FinderWindow.xaml#L74) TextBlock SendCount · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0756 [L83](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/FinderWindow.xaml#L83) local:RadarView Radar · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0757 [L84](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/FinderWindow.xaml#L84) Button SettingsButton · 布局、所有可达状态、鼠标与键盘操作

### 样式动效 · app/client/FinderWindow.xaml

- [ ] G0758 [L28](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/FinderWindow.xaml#L28) &lt;ControlTemplate.Triggers&gt;
- [ ] G0759 [L29](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/FinderWindow.xaml#L29) &lt;Trigger Property=&quot;IsMouseOver&quot; Value=&quot;True&quot;&gt;

### 动态绑定 · app/client/FinderWindow.xaml.cs

- [ ] G0760 [L24](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/FinderWindow.xaml.cs#L24) App.Instance.Model.Files.CollectionChanged += OnFilesChanged;
- [ ] G0761 [L103](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/FinderWindow.xaml.cs#L103) add.Click += (_, _) =&gt; PickFiles();
- [ ] G0762 [L110](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/FinderWindow.xaml.cs#L110) clear.Click += (_, _) =&gt; files.Clear();

### 逻辑 · app/client/FinderWindow.xaml.cs

- [ ] G0763 [L18](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/FinderWindow.xaml.cs#L18) public FinderWindow
- [ ] G0764 [L37](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/FinderWindow.xaml.cs#L37) void OnFilesChanged
- [ ] G0765 [L39](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/FinderWindow.xaml.cs#L39) void UpdateSendCount
- [ ] G0766 [L48](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/FinderWindow.xaml.cs#L48) void RestorePlace
- [ ] G0767 [L72](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/FinderWindow.xaml.cs#L72) void SavePlace
- [ ] G0768 [L83](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/FinderWindow.xaml.cs#L83) void CloseLight_Click
- [ ] G0769 [L85](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/FinderWindow.xaml.cs#L85) void MinLight_Click
- [ ] G0770 [L87](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/FinderWindow.xaml.cs#L87) void ZoomLight_Click
- [ ] G0771 [L90](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/FinderWindow.xaml.cs#L90) void ClearStaged_Click
- [ ] G0772 [L92](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/FinderWindow.xaml.cs#L92) void Settings_Click
- [ ] G0773 [L95](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/FinderWindow.xaml.cs#L95) void SendMenu_Click
- [ ] G0774 [L119](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/FinderWindow.xaml.cs#L119) void PickFiles
- [ ] G0775 [L132](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/FinderWindow.xaml.cs#L132) void Window_PreviewDragEnter
- [ ] G0776 [L134](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/FinderWindow.xaml.cs#L134) void Window_PreviewDragOver
- [ ] G0777 [L149](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/FinderWindow.xaml.cs#L149) void Window_PreviewDrop
- [ ] G0778 [L164](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/FinderWindow.xaml.cs#L164) static bool HasSingleThemeFile
- [ ] G0779 [L169](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/FinderWindow.xaml.cs#L169) Device? DeviceAt

### 事件 · app/client/HistoryWindow.xaml

- [ ] G0780 [L19](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/HistoryWindow.xaml#L19) Button Close · Click → Close_Click
- [ ] G0781 [L37](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/HistoryWindow.xaml#L37) RadioButton FilterAll · Checked → Filter_Changed
- [ ] G0782 [L38](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/HistoryWindow.xaml#L38) RadioButton FilterReceived · Checked → Filter_Changed
- [ ] G0783 [L39](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/HistoryWindow.xaml#L39) RadioButton FilterSent · Checked → Filter_Changed
- [ ] G0784 [L43](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/HistoryWindow.xaml#L43) TextBox SearchBox · TextChanged → Search_Changed
- [ ] G0785 [L51](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/HistoryWindow.xaml#L51) ScrollViewer · VerticalScrollBarVisibility → Auto
- [ ] G0786 [L61](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/HistoryWindow.xaml#L61) Button copyBtn · Click → Copy_Click
- [ ] G0787 [L65](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/HistoryWindow.xaml#L65) Button openBtn · Click → Open_Click
- [ ] G0788 [L67](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/HistoryWindow.xaml#L67) Button resendBtn · Click → Resend_Click
- [ ] G0789 [L69](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/HistoryWindow.xaml#L69) Button Remove · Click → Delete_Click
- [ ] G0790 [L110](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/HistoryWindow.xaml#L110) Button ClearButton · Click → Clear_Click

### 控件 · app/client/HistoryWindow.xaml

- [ ] G0791 [L1](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/HistoryWindow.xaml#L1) Window · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0792 [L19](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/HistoryWindow.xaml#L19) Button Close · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0793 [L37](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/HistoryWindow.xaml#L37) RadioButton FilterAll · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0794 [L38](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/HistoryWindow.xaml#L38) RadioButton FilterReceived · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0795 [L39](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/HistoryWindow.xaml#L39) RadioButton FilterSent · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0796 [L43](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/HistoryWindow.xaml#L43) TextBox SearchBox · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0797 [L44](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/HistoryWindow.xaml#L44) TextBlock SearchHint · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0798 [L53](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/HistoryWindow.xaml#L53) TextBlock EmptyText · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0799 [L55](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/HistoryWindow.xaml#L55) ItemsControl HistoryList · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0800 [L61](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/HistoryWindow.xaml#L61) Button copyBtn · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0801 [L65](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/HistoryWindow.xaml#L65) Button openBtn · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0802 [L67](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/HistoryWindow.xaml#L67) Button resendBtn · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0803 [L69](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/HistoryWindow.xaml#L69) Button Remove · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0804 [L74](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/HistoryWindow.xaml#L74) TextBlock glyph · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0805 [L78](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/HistoryWindow.xaml#L78) TextBlock detail · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0806 [L110](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/HistoryWindow.xaml#L110) Button ClearButton · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0807 [L112](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/HistoryWindow.xaml#L112) TextBlock StatusText · 布局、所有可达状态、鼠标与键盘操作

### 样式动效 · app/client/HistoryWindow.xaml

- [ ] G0808 [L82](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/HistoryWindow.xaml#L82) &lt;DataTemplate.Triggers&gt;
- [ ] G0809 [L83](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/HistoryWindow.xaml#L83) &lt;DataTrigger Binding=&quot;{Binding CanCopy}&quot; Value=&quot;False&quot;&gt;
- [ ] G0810 [L86](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/HistoryWindow.xaml#L86) &lt;DataTrigger Binding=&quot;{Binding CanOpen}&quot; Value=&quot;False&quot;&gt;
- [ ] G0811 [L89](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/HistoryWindow.xaml#L89) &lt;DataTrigger Binding=&quot;{Binding CanResend}&quot; Value=&quot;True&quot;&gt;
- [ ] G0812 [L92](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/HistoryWindow.xaml#L92) &lt;DataTrigger Binding=&quot;{Binding IsLink}&quot; Value=&quot;True&quot;&gt;
- [ ] G0813 [L96](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/HistoryWindow.xaml#L96) &lt;DataTrigger Binding=&quot;{Binding Failed}&quot; Value=&quot;True&quot;&gt;

### 动态绑定 · app/client/HistoryWindow.xaml.cs

- [ ] G0814 [L17](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/HistoryWindow.xaml.cs#L17) A.Model.History.CollectionChanged += OnHistoryChanged;

### 逻辑 · app/client/HistoryWindow.xaml.cs

- [ ] G0815 [L13](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/HistoryWindow.xaml.cs#L13) public HistoryWindow
- [ ] G0816 [L22](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/HistoryWindow.xaml.cs#L22) void OnHistoryChanged
- [ ] G0817 [L24](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/HistoryWindow.xaml.cs#L24) void Filter_Changed
- [ ] G0818 [L30](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/HistoryWindow.xaml.cs#L30) void Search_Changed
- [ ] G0819 [L37](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/HistoryWindow.xaml.cs#L37) void Refresh
- [ ] G0820 [L55](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/HistoryWindow.xaml.cs#L55) async void Copy_Click
- [ ] G0821 [L75](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/HistoryWindow.xaml.cs#L75) void Open_Click
- [ ] G0822 [L81](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/HistoryWindow.xaml.cs#L81) void Resend_Click
- [ ] G0823 [L98](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/HistoryWindow.xaml.cs#L98) void Delete_Click
- [ ] G0824 [L104](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/HistoryWindow.xaml.cs#L104) void Clear_Click
- [ ] G0825 [L112](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/HistoryWindow.xaml.cs#L112) void Close_Click

### 逻辑 · app/client/Hotkey.cs

- [ ] G0826 [L27](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Hotkey.cs#L27) Hotkey
- [ ] G0827 [L34](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Hotkey.cs#L34) public static Hotkey? Register
- [ ] G0828 [L46](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Hotkey.cs#L46) public static bool TryParse
- [ ] G0829 [L67](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Hotkey.cs#L67) public static string? FromKeys
- [ ] G0830 [L82](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Hotkey.cs#L82) public static string Show
- [ ] G0831 [L86](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Hotkey.cs#L86) IntPtr Hook
- [ ] G0832 [L92](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Hotkey.cs#L92) public void Dispose

### 事件 · app/client/MacImportWindow.xaml

- [ ] G0833 [L17](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MacImportWindow.xaml#L17) Button {local:T send.close} · Click → Cancel_Click
- [ ] G0834 [L32](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MacImportWindow.xaml#L32) Button FolderButton · Click → Folder_Click
- [ ] G0835 [L44](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MacImportWindow.xaml#L44) Button {local:T aid.browse} · Click → Contacts_Click
- [ ] G0836 [L55](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MacImportWindow.xaml#L55) Button {local:T set.cancel} · Click → Cancel_Click
- [ ] G0837 [L56](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MacImportWindow.xaml#L56) Button ImportButton · Click → Import_Click

### 控件 · app/client/MacImportWindow.xaml

- [ ] G0838 [L1](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MacImportWindow.xaml#L1) Window · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0839 [L17](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MacImportWindow.xaml#L17) Button {local:T send.close} · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0840 [L30](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MacImportWindow.xaml#L30) TextBlock FolderLabel · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0841 [L32](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MacImportWindow.xaml#L32) Button FolderButton · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0842 [L34](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MacImportWindow.xaml#L34) TextBox FolderBox · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0843 [L37](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MacImportWindow.xaml#L37) StackPanel PassphrasePanel · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0844 [L38](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MacImportWindow.xaml#L38) TextBlock PassphraseLabel · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0845 [L39](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MacImportWindow.xaml#L39) PasswordBox PassphraseBox · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0846 [L42](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MacImportWindow.xaml#L42) TextBlock ContactsLabel · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0847 [L44](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MacImportWindow.xaml#L44) Button {local:T aid.browse} · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0848 [L46](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MacImportWindow.xaml#L46) TextBox ContactsBox · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0849 [L49](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MacImportWindow.xaml#L49) TextBlock ErrorText · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0850 [L55](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MacImportWindow.xaml#L55) Button {local:T set.cancel} · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0851 [L56](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MacImportWindow.xaml#L56) Button ImportButton · 布局、所有可达状态、鼠标与键盘操作

### 逻辑 · app/client/MacImportWindow.xaml.cs

- [ ] G0852 [L9](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MacImportWindow.xaml.cs#L9) public MacImportWindow
- [ ] G0853 [L17](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MacImportWindow.xaml.cs#L17) void Folder_Click
- [ ] G0854 [L28](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MacImportWindow.xaml.cs#L28) internal static string? PickContacts
- [ ] G0855 [L34](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MacImportWindow.xaml.cs#L34) void Contacts_Click
- [ ] G0856 [L39](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MacImportWindow.xaml.cs#L39) void Import_Click
- [ ] G0857 [L74](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MacImportWindow.xaml.cs#L74) void Cancel_Click

### 事件 · app/client/MainWindow.xaml

- [ ] G0858 [L57](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L57) Button Close · Click → Close_Click
- [ ] G0859 [L59](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L59) Button Minimize · Click → Close_Click
- [ ] G0860 [L65](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L65) Button WifiButton · Click → Wifi_Click
- [ ] G0861 [L71](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L71) Button {local:T main.settings} · Click → Settings_Click
- [ ] G0862 [L76](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L76) Button WinCloseButton · Click → Close_Click
- [ ] G0863 [L82](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L82) Button MarkButton · Click → Mark_Click
- [ ] G0864 [L93](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L93) ToggleButton StatusPill · Checked → StatusPill_Checked
- [ ] G0865 [L152](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L152) CheckBox AllowToggle · Click → Allow_Click
- [ ] G0866 [L156](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L156) CheckBox AutoAcceptToggle · Click → AutoAccept_Click
- [ ] G0867 [L163](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L163) CheckBox MtaRelayToggle · Click → MtaRelay_Click
- [ ] G0868 [L172](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L172) RadioButton QuickConcurrent · Click → QuickMode_Click
- [ ] G0869 [L173](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L173) RadioButton QuickOnDemand · Click → QuickMode_Click
- [ ] G0870 [L174](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L174) RadioButton QuickOff · Click → QuickMode_Click
- [ ] G0871 [L178](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L178) Button {local:T tray.report} · Click → Report_Click
- [ ] G0872 [L192](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L192) Button {local:T update.now} · Click → UpdateNow_Click
- [ ] G0873 [L193](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L193) Button {local:T update.later} · Click → UpdateLater_Click
- [ ] G0874 [L202](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L202) ScrollViewer · VerticalScrollBarVisibility → Auto
- [ ] G0875 [L225](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L225) Button {local:T main.add} · Click → Add_Click
- [ ] G0876 [L226](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L226) Button PasteButton · Click → Paste_Click
- [ ] G0877 [L227](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L227) Button ClearButton · Click → Clear_Click
- [ ] G0878 [L245](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L245) Button Remove · Click → RemoveFile_Click
- [ ] G0879 [L260](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L260) Button {local:T main.allHistory} · Click → History_Click
- [ ] G0880 [L264](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L264) RadioButton RecentReceivedTab · Checked → RecentTab_Checked
- [ ] G0881 [L266](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L266) RadioButton RecentSentTab · Checked → RecentTab_Checked
- [ ] G0882 [L278](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L278) Button copy · Click → Copy_Click
- [ ] G0883 [L282](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L282) Button open · Click → Open_Click
- [ ] G0884 [L322](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L322) Button {local:T main.change} · Click → ChangeFolder_Click
- [ ] G0885 [L323](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L323) Button {local:T main.openFolder} · Click → OpenFolder_Click

### 控件 · app/client/MainWindow.xaml

- [ ] G0886 [L1](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L1) Window · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0887 [L18](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L18) Border row · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0888 [L21](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L21) Ellipse ring · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0889 [L22](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L22) Ellipse dot · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0890 [L41](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L41) Grid Root · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0891 [L55](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L55) StackPanel MacLights · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0892 [L57](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L57) Button Close · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0893 [L59](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L59) Button Minimize · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0894 [L61](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L61) Button · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0895 [L65](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L65) Button WifiButton · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0896 [L68](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L68) TextBlock WifiText · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0897 [L71](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L71) Button {local:T main.settings} · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0898 [L75](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L75) Border WinCloseSep · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0899 [L76](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L76) Button WinCloseButton · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0900 [L82](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L82) Button MarkButton · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0901 [L85](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L85) local:AirDropMark Mark · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0902 [L86](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L86) Image BrandArtImage · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0903 [L90](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L90) local:CatMark TitleCatMark · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0904 [L93](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L93) ToggleButton StatusPill · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0905 [L97](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L97) Border b · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0906 [L107](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L107) Ellipse StatusDot · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0907 [L109](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L109) TextBlock StatusText · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0908 [L122](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L122) Popup ReceivePopup · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0909 [L130](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L130) DropShadowEffect ReceiveShadow · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0910 [L133](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L133) StackPanel ReceiveList · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0911 [L134](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L134) TextBlock ReceiveTip · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0912 [L141](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L141) Popup StatusPopup · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0913 [L149](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L149) DropShadowEffect StatusShadow · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0914 [L152](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L152) CheckBox AllowToggle · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0915 [L156](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L156) CheckBox AutoAcceptToggle · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0916 [L159](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L159) TextBlock AutoAcceptSub · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0917 [L162](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L162) DockPanel MtaRelayRow · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0918 [L163](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L163) CheckBox MtaRelayToggle · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0919 [L166](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L166) TextBlock RelayPairText · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0920 [L172](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L172) RadioButton QuickConcurrent · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0921 [L173](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L173) RadioButton QuickOnDemand · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0922 [L174](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L174) RadioButton QuickOff · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0923 [L178](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L178) Button {local:T tray.report} · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0924 [L179](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L179) TextBlock ChannelTip · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0925 [L188](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L188) Border UpdateBar · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0926 [L192](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L192) Button {local:T update.now} · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0927 [L193](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L193) Button {local:T update.later} · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0928 [L195](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L195) TextBlock UpdateText · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0929 [L198](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L198) StackPanel PluginBarsHost · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0930 [L205](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L205) local:RadarView Radar · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0931 [L212](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L212) Rectangle FilesOutline · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0932 [L225](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L225) Button {local:T main.add} · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0933 [L226](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L226) Button PasteButton · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0934 [L227](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L227) Button ClearButton · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0935 [L234](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L234) DockPanel FilesRow · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0936 [L235](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L235) TextBlock FilesCount · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0937 [L245](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L245) Button Remove · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0938 [L260](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L260) Button {local:T main.allHistory} · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0939 [L264](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L264) RadioButton RecentReceivedTab · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0940 [L266](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L266) RadioButton RecentSentTab · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0941 [L271](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L271) TextBlock NothingReceived · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0942 [L272](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L272) ItemsControl ReceivedList · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0943 [L275](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L275) Border card · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0944 [L278](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L278) Button copy · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0945 [L282](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L282) Button open · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0946 [L285](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L285) TextBlock glyph · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0947 [L288](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L288) Run tail · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0948 [L322](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L322) Button {local:T main.change} · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0949 [L323](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L323) Button {local:T main.openFolder} · 布局、所有可达状态、鼠标与键盘操作
- [ ] G0950 [L327](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L327) TextBlock FolderText · 布局、所有可达状态、鼠标与键盘操作

### 样式动效 · app/client/MainWindow.xaml

- [ ] G0951 [L27](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L27) &lt;ControlTemplate.Triggers&gt;
- [ ] G0952 [L28](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L28) &lt;Trigger Property=&quot;IsMouseOver&quot; Value=&quot;True&quot;&gt;
- [ ] G0953 [L29](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L29) &lt;Trigger Property=&quot;IsChecked&quot; Value=&quot;True&quot;&gt;
- [ ] G0954 [L100](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L100) &lt;ControlTemplate.Triggers&gt;
- [ ] G0955 [L101](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L101) &lt;Trigger Property=&quot;IsMouseOver&quot; Value=&quot;True&quot;&gt;
- [ ] G0956 [L102](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L102) &lt;Trigger Property=&quot;IsKeyboardFocused&quot; Value=&quot;True&quot;&gt;
- [ ] G0957 [L293](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L293) &lt;DataTemplate.Triggers&gt;
- [ ] G0958 [L294](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L294) &lt;DataTrigger Binding=&quot;{Binding CanCopy}&quot; Value=&quot;False&quot;&gt;
- [ ] G0959 [L297](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L297) &lt;DataTrigger Binding=&quot;{Binding CanOpen}&quot; Value=&quot;False&quot;&gt;
- [ ] G0960 [L300](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L300) &lt;DataTrigger Binding=&quot;{Binding IsLink}&quot; Value=&quot;True&quot;&gt;
- [ ] G0961 [L304](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml#L304) &lt;DataTrigger Binding=&quot;{Binding Failed}&quot; Value=&quot;True&quot;&gt;

### 动态绑定 · app/client/MainWindow.xaml.cs

- [ ] G0962 [L31](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml.cs#L31) Application.Current.Deactivated += OnAppDeactivated;
- [ ] G0963 [L33](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml.cs#L33) A.Model.Files.CollectionChanged += OnFiles;
- [ ] G0964 [L34](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml.cs#L34) A.Model.History.CollectionChanged += OnHistory;
- [ ] G0965 [L35](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml.cs#L35) A.Model.PropertyChanged += OnModel;
- [ ] G0966 [L36](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml.cs#L36) A.QuickModes.Changed += RefreshQuickMode;
- [ ] G0967 [L37](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml.cs#L37) A.PluginUiChanged += RefreshPluginBars;
- [ ] G0968 [L88](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml.cs#L88) btn.Click += (_, _) =&gt; A.SendPluginUiAction(plugin, &quot;bar&quot;, action.Id);
- [ ] G0969 [L299](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml.cs#L299) b.Click += (_, _) =&gt; pick();
- [ ] G0970 [L413](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml.cs#L413) t.Tick += (_, _) =&gt;
- [ ] G0971 [L435](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml.cs#L435) t.Tick += (_, _) =&gt;

### 动效调用 · app/client/MainWindow.xaml.cs

- [ ] G0972 [L461](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml.cs#L461) Motion.FadeOut(Root, Native.TaskbarEdgeAtCursor() == 1 ? -14 : 14, () =&gt; { _closing = false; Hide(); A.WindowClosed(); });
- [ ] G0973 [L467](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml.cs#L467) public void Reveal() =&gt; Motion.FadeIn(Root, Native.TaskbarEdgeAtCursor() == 1 ? -18 : 18, 260);

### 逻辑 · app/client/MainWindow.xaml.cs

- [ ] G0974 [L23](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml.cs#L23) public MainWindow
- [ ] G0975 [L65](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml.cs#L65) void RefreshPluginBars
- [ ] G0976 [L130](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml.cs#L130) public void RefreshThemeVisuals
- [ ] G0977 [L148](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml.cs#L148) public void FolderChanged
- [ ] G0978 [L150](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml.cs#L150) void OnModel
- [ ] G0979 [L153](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml.cs#L153) void ShowState
- [ ] G0980 [L168](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml.cs#L168) public static
- [ ] G0981 [L181](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml.cs#L181) void StatusPill_Checked
- [ ] G0982 [L199](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml.cs#L199) void RefreshQuickMode
- [ ] G0983 [L214](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml.cs#L214) void UpdateAutoAcceptUi
- [ ] G0984 [L226](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml.cs#L226) void AutoAccept_Click
- [ ] G0985 [L232](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml.cs#L232) void MtaRelay_Click
- [ ] G0986 [L234](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml.cs#L234) void QuickMode_Click
- [ ] G0987 [L241](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml.cs#L241) void Mark_Click
- [ ] G0988 [L262](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml.cs#L262) public void ShowMark
- [ ] G0989 [L271](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml.cs#L271) Button Choice
- [ ] G0990 [L303](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml.cs#L303) void StatusPopup_Closed
- [ ] G0991 [L304](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml.cs#L304) void Allow_Click
- [ ] G0992 [L308](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml.cs#L308) void OnFiles
- [ ] G0993 [L317](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml.cs#L317) void OnHistory
- [ ] G0994 [L327](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml.cs#L327) void RecentTab_Checked
- [ ] G0995 [L328](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml.cs#L328) void History_Click
- [ ] G0996 [L330](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml.cs#L330) void OnDrop
- [ ] G0997 [L335](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml.cs#L335) Modal
- [ ] G0998 [L341](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml.cs#L341) void Add_Click
- [ ] G0999 [L348](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml.cs#L348) void RefreshPaste
- [ ] G1000 [L350](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml.cs#L350) void Paste_Click
- [ ] G1001 [L352](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml.cs#L352) void OnPreviewKeyDown
- [ ] G1002 [L359](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml.cs#L359) bool PasteFromClipboard
- [ ] G1003 [L368](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml.cs#L368) void Clear_Click
- [ ] G1004 [L370](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml.cs#L370) void RemoveFile_Click
- [ ] G1005 [L377](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml.cs#L377) void Settings_Click
- [ ] G1006 [L378](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml.cs#L378) void Wifi_Click
- [ ] G1007 [L379](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml.cs#L379) void Report_Click
- [ ] G1008 [L380](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml.cs#L380) void Close_Click
- [ ] G1009 [L398](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml.cs#L398) void OnAppDeactivated
- [ ] G1010 [L429](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml.cs#L429) void WaitForRelease
- [ ] G1011 [L454](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml.cs#L454) public void Shut
- [ ] G1012 [L467](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml.cs#L467) public void Reveal
- [ ] G1013 [L473](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml.cs#L473) public void DockRight
- [ ] G1014 [L500](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml.cs#L500) T Modal&lt;T&gt;
- [ ] G1015 [L507](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml.cs#L507) async void UpdateNow_Click
- [ ] G1016 [L515](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml.cs#L515) void UpdateLater_Click
- [ ] G1017 [L522](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml.cs#L522) void ChangeFolder_Click
- [ ] G1018 [L533](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml.cs#L533) void OpenFolder_Click
- [ ] G1019 [L539](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml.cs#L539) void Open_Click
- [ ] G1020 [L545](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml.cs#L545) async void Copy_Click
- [ ] G1021 [L563](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml.cs#L563) public object? Convert
- [ ] G1022 [L565](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MainWindow.xaml.cs#L565) public object? ConvertBack

### 逻辑 · app/client/MediaHelper.cs

- [ ] G1023 [L20](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MediaHelper.cs#L20) public static bool IsImage
- [ ] G1024 [L21](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MediaHelper.cs#L21) public static bool IsToastPreviewable
- [ ] G1025 [L22](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MediaHelper.cs#L22) public static bool IsHeic
- [ ] G1026 [L23](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MediaHelper.cs#L23) public static bool IsMotion
- [ ] G1027 [L29](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MediaHelper.cs#L29) public static bool IsInsideFolder
- [ ] G1028 [L35](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MediaHelper.cs#L35) public static bool CopyToClipboard
- [ ] G1029 [L102](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MediaHelper.cs#L102) public static bool OpenRecord
- [ ] G1030 [L110](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MediaHelper.cs#L110) public static bool OpenUrl
- [ ] G1031 [L121](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MediaHelper.cs#L121) public static bool RevealInExplorer
- [ ] G1032 [L140](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MediaHelper.cs#L140) static BitmapSource? TryLoadBitmap
- [ ] G1033 [L159](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MediaHelper.cs#L159) public static bool TryConvertHeicToJpg
- [ ] G1034 [L187](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MediaHelper.cs#L187) static BitmapSource ApplyExifOrientation
- [ ] G1035 [L212](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MediaHelper.cs#L212) internal static string SaveConvertedJpeg
- [ ] G1036 [L246](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MediaHelper.cs#L246) public static long SumBytes
- [ ] G1037 [L262](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MediaHelper.cs#L262) static HttpClient CreateThumbHttp
- [ ] G1038 [L283](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MediaHelper.cs#L283) public static byte[]? TryBuildAirDropFileIcon
- [ ] G1039 [L359](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MediaHelper.cs#L359) public static int AirDropIconSelfTest
- [ ] G1040 [L443](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MediaHelper.cs#L443) public static string? PrepareToastPreview
- [ ] G1041 [L475](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MediaHelper.cs#L475) public static string? TryExtractYoutubeId
- [ ] G1042 [L527](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MediaHelper.cs#L527) static async Task&lt;string?&gt; FetchYoutubeTitleAsync
- [ ] G1043 [L543](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MediaHelper.cs#L543) static async Task&lt;byte[]?&gt; FetchPreviewBytesAsync
- [ ] G1044 [L552](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MediaHelper.cs#L552) internal static async Task&lt;byte[]?&gt; ReadPreviewBytesAsync
- [ ] G1045 [L570](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MediaHelper.cs#L570) static async Task&lt;string?&gt; FetchYoutubeThumb16x9Async
- [ ] G1046 [L663](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MediaHelper.cs#L663) static string? ExtractMetaContent
- [ ] G1047 [L679](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/MediaHelper.cs#L679) static async Task&lt;string?&gt; DownloadPreviewImageAsync

### 逻辑 · app/client/Model.cs

- [ ] G1048 [L11](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Model.cs#L11) protected void Set&lt;T&gt;
- [ ] G1049 [L17](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Model.cs#L17) protected void Raise
- [ ] G1050 [L68](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Model.cs#L68) public void RefreshThemeArt
- [ ] G1051 [L96](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Model.cs#L96) public void MarkStale
- [ ] G1052 [L102](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Model.cs#L102) public void ClearStale
- [ ] G1053 [L160](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Model.cs#L160) public void RaiseStored

### 事件 · app/client/ModuleDialogWindow.xaml

- [ ] G1054 [L1](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ModuleDialogWindow.xaml#L1) Window · KeyDown → Window_KeyDown
- [ ] G1055 [L33](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ModuleDialogWindow.xaml#L33) Button {local:T send.close} · Click → Close_Click
- [ ] G1056 [L37](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ModuleDialogWindow.xaml#L37) DockPanel · MouseLeftButtonDown → HeaderDrag
- [ ] G1057 [L52](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ModuleDialogWindow.xaml#L52) ScrollViewer BodyScroll · VerticalScrollBarVisibility → Auto
- [ ] G1058 [L65](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ModuleDialogWindow.xaml#L65) Hyperlink BlockLink · Click → Block_Click

### 控件 · app/client/ModuleDialogWindow.xaml

- [ ] G1059 [L1](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ModuleDialogWindow.xaml#L1) Window · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1060 [L21](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ModuleDialogWindow.xaml#L21) DropShadowEffect CardShadow · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1061 [L33](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ModuleDialogWindow.xaml#L33) Button {local:T send.close} · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1062 [L44](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ModuleDialogWindow.xaml#L44) TextBlock WhoText · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1063 [L51](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ModuleDialogWindow.xaml#L51) TextBlock LeadText · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1064 [L52](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ModuleDialogWindow.xaml#L52) ScrollViewer BodyScroll · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1065 [L53](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ModuleDialogWindow.xaml#L53) TextBlock BodyText · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1066 [L55](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ModuleDialogWindow.xaml#L55) StackPanel InputPanel · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1067 [L56](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ModuleDialogWindow.xaml#L56) TextBlock InputLabel · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1068 [L57](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ModuleDialogWindow.xaml#L57) TextBox InputBox · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1069 [L63](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ModuleDialogWindow.xaml#L63) WrapPanel ButtonRow · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1070 [L65](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ModuleDialogWindow.xaml#L65) Hyperlink BlockLink · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1071 [L65](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ModuleDialogWindow.xaml#L65) Run BlockText · 布局、所有可达状态、鼠标与键盘操作

### 动态绑定 · app/client/ModuleDialogWindow.xaml.cs

- [ ] G1072 [L60](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ModuleDialogWindow.xaml.cs#L60) button.Click += (_, _) =&gt; { Pressed = index; Close(); };
- [ ] G1073 [L68](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ModuleDialogWindow.xaml.cs#L68) timer.Tick += (_, _) =&gt; { timer.Stop(); ButtonRow.IsEnabled = true; };

### 逻辑 · app/client/ModuleDialogWindow.xaml.cs

- [ ] G1074 [L25](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ModuleDialogWindow.xaml.cs#L25) public ModuleDialogWindow
- [ ] G1075 [L73](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ModuleDialogWindow.xaml.cs#L73) public void RefreshThemeVisuals
- [ ] G1076 [L75](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ModuleDialogWindow.xaml.cs#L75) void HeaderDrag
- [ ] G1077 [L82](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ModuleDialogWindow.xaml.cs#L82) void Block_Click
- [ ] G1078 [L84](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ModuleDialogWindow.xaml.cs#L84) void Close_Click
- [ ] G1079 [L86](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ModuleDialogWindow.xaml.cs#L86) void Window_KeyDown

### 动态绑定 · app/client/Native.cs

- [ ] G1080 [L129](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Native.cs#L129) w.SourceInitialized += (_, _) =&gt;

### 逻辑 · app/client/Native.cs

- [ ] G1081 [L19](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Native.cs#L19) public static bool AppsUseDarkTheme
- [ ] G1082 [L31](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Native.cs#L31) static bool TransparencyEnabled
- [ ] G1083 [L43](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Native.cs#L43) static bool AccentOnTitleBars
- [ ] G1084 [L50](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Native.cs#L50) internal static bool MicaAllowed
- [ ] G1085 [L58](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Native.cs#L58) public static bool ApplyMica
- [ ] G1086 [L106](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Native.cs#L106) public static void SyncBackdrop
- [ ] G1087 [L119](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Native.cs#L119) public static void Chrome
- [ ] G1088 [L144](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Native.cs#L144) public static bool LeftButtonDown
- [ ] G1089 [L152](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Native.cs#L152) public static bool AnyDragButtonDown
- [ ] G1090 [L167](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Native.cs#L167) static void NoSystemButtons
- [ ] G1091 [L174](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Native.cs#L174) public static Rect WorkArea
- [ ] G1092 [L188](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Native.cs#L188) public static Rect WorkAreaOf
- [ ] G1093 [L207](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Native.cs#L207) public static int TaskbarEdge
- [ ] G1094 [L231](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Native.cs#L231) static System.Drawing.Rectangle DockArea
- [ ] G1095 [L269](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Native.cs#L269) public static int TaskbarEdgeAtCursor
- [ ] G1096 [L277](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Native.cs#L277) public static void DockBottomRight
- [ ] G1097 [L293](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Native.cs#L293) SetWindowPos
- [ ] G1098 [L323](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Native.cs#L323) static double DpiScaleAt
- [ ] G1099 [L339](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Native.cs#L339) public static bool ShowDialog
- [ ] G1100 [L359](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Native.cs#L359) SetWindowPos
- [ ] G1101 [L406](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Native.cs#L406) public static void DockFloat
- [ ] G1102 [L420](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Native.cs#L420) var
- [ ] G1103 [L425](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Native.cs#L425) internal static
- [ ] G1104 [L434](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Native.cs#L434) internal static
- [ ] G1105 [L475](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Native.cs#L475) public static void ClampMovingRect
- [ ] G1106 [L482](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Native.cs#L482) var
- [ ] G1107 [L493](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Native.cs#L493) public static
- [ ] G1108 [L504](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Native.cs#L504) public static
- [ ] G1109 [L513](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Native.cs#L513) var
- [ ] G1110 [L521](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Native.cs#L521) internal static
- [ ] G1111 [L537](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Native.cs#L537) public static void SetFloatingExStyle
- [ ] G1112 [L551](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Native.cs#L551) static IntPtr FindDialog
- [ ] G1113 [L554](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Native.cs#L554) EnumWindows
- [ ] G1114 [L571](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Native.cs#L571) static void FitWorkArea
- [ ] G1115 [L591](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Native.cs#L591) SetWindowPos
- [ ] G1116 [L603](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Native.cs#L603) public static System.Windows.Media.Color Accent

### 动态绑定 · app/client/Radar.cs

- [ ] G1117 [L347](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Radar.cs#L347) fade.Completed += (_, _) =&gt;

### 动效调用 · app/client/Radar.cs

- [ ] G1118 [L5](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Radar.cs#L5) using System.Windows.Media.Animation;
- [ ] G1119 [L122](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Radar.cs#L122) if (_was.TryGetValue(child, out var old) &amp;&amp; old is Point from &amp;&amp; (from - at).Length &gt; 0.5 &amp;&amp; !Motion.Reduced)
- [ ] G1120 [L126](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Radar.cs#L126) var ease = new FluentEase();
- [ ] G1121 [L128](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Radar.cs#L128) move.BeginAnimation(TranslateTransform.XProperty, new DoubleAnimation(from.X - at.X + move.X, 0, t) { EasingFunction = ease });
- [ ] G1122 [L129](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Radar.cs#L129) move.BeginAnimation(TranslateTransform.YProperty, new DoubleAnimation(from.Y - at.Y + move.Y, 0, t) { EasingFunction = ease });
- [ ] G1123 [L181](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Radar.cs#L181) if (Motion.Reduced || to &lt;= 0 || to &lt; from) { BeginAnimation(ShownProperty, null); SetValue(ShownProperty, to); return; }
- [ ] G1124 [L182](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Radar.cs#L182) BeginAnimation(ShownProperty, new DoubleAnimation(to, TimeSpan.FromMilliseconds(250)), HandoffBehavior.SnapshotAndReplace);
- [ ] G1125 [L187](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Radar.cs#L187) if (Waiting &amp;&amp; IsVisible &amp;&amp; !Motion.Reduced)
- [ ] G1126 [L190](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Radar.cs#L190) _turn.BeginAnimation(RotateTransform.AngleProperty,
- [ ] G1127 [L191](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Radar.cs#L191) new DoubleAnimation(0, 360, TimeSpan.FromSeconds(1.2)) { RepeatBehavior = RepeatBehavior.Forever });
- [ ] G1128 [L195](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Radar.cs#L195) _turn.BeginAnimation(RotateTransform.AngleProperty, null);
- [ ] G1129 [L293](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Radar.cs#L293) public sealed class FluentEase : EasingFunctionBase
- [ ] G1130 [L300](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Radar.cs#L300) public FluentEase() =&gt; EasingMode = EasingMode.EaseIn; // the curve as given, not mirrored
- [ ] G1131 [L323](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Radar.cs#L323) public static bool Reduced =&gt; !ForceOn &amp;&amp; !SystemParameters.ClientAreaAnimation;
- [ ] G1132 [L325](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Radar.cs#L325) static readonly IEasingFunction Out = new FluentEase();
- [ ] G1133 [L326](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Radar.cs#L326) static readonly IEasingFunction In = new FluentEase { X1 = 0.7, Y1 = 0, X2 = 1, Y2 = 0.5 }; // Fluent &quot;accelerate&quot;
- [ ] G1134 [L335](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Radar.cs#L335) e.BeginAnimation(UIElement.OpacityProperty, new DoubleAnimation(0, 1, t) { EasingFunction = Out });
- [ ] G1135 [L336](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Radar.cs#L336) move.BeginAnimation(TranslateTransform.YProperty, new DoubleAnimation(rise, 0, t) { EasingFunction = Out });
- [ ] G1136 [L346](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Radar.cs#L346) var fade = new DoubleAnimation(1, 0, t) { EasingFunction = In };
- [ ] G1137 [L350](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Radar.cs#L350) e.BeginAnimation(UIElement.OpacityProperty, null);
- [ ] G1138 [L351](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Radar.cs#L351) move.BeginAnimation(TranslateTransform.YProperty, null);
- [ ] G1139 [L353](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Radar.cs#L353) move.BeginAnimation(TranslateTransform.YProperty, new DoubleAnimation(0, fall, t) { EasingFunction = In });
- [ ] G1140 [L354](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Radar.cs#L354) e.BeginAnimation(UIElement.OpacityProperty, fade);
- [ ] G1141 [L364](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Radar.cs#L364) var a = new DoubleAnimationUsingKeyFrames { Duration = TimeSpan.FromMilliseconds(420) };
- [ ] G1142 [L365](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Radar.cs#L365) a.KeyFrames.Add(new EasingDoubleKeyFrame(1.15, KeyTime.FromTimeSpan(TimeSpan.FromMilliseconds(160)), Out));
- [ ] G1143 [L366](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Radar.cs#L366) a.KeyFrames.Add(new EasingDoubleKeyFrame(1, KeyTime.FromTimeSpan(TimeSpan.FromMilliseconds(420)), Out));
- [ ] G1144 [L367](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Radar.cs#L367) s.BeginAnimation(ScaleTransform.ScaleXProperty, a);
- [ ] G1145 [L368](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Radar.cs#L368) s.BeginAnimation(ScaleTransform.ScaleYProperty, a);

### 逻辑 · app/client/Radar.cs

- [ ] G1146 [L25](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Radar.cs#L25) public static RadarGeometry For
- [ ] G1147 [L46](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Radar.cs#L46) public static double Angle
- [ ] G1148 [L49](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Radar.cs#L49) public Point IconCenter
- [ ] G1149 [L70](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Radar.cs#L70) public static bool GetBubbleAbove
- [ ] G1150 [L71](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Radar.cs#L71) public static void SetBubbleAbove
- [ ] G1151 [L78](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Radar.cs#L78) static void PlaceBubble
- [ ] G1152 [L86](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Radar.cs#L86) protected override Size MeasureOverride
- [ ] G1153 [L94](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Radar.cs#L94) protected override Size ArrangeOverride
- [ ] G1154 [L120](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Radar.cs#L120) void Glide
- [ ] G1155 [L168](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Radar.cs#L168) public ProgressRing
- [ ] G1156 [L178](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Radar.cs#L178) void Moved
- [ ] G1157 [L185](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Radar.cs#L185) void Spin
- [ ] G1158 [L200](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Radar.cs#L200) protected override void OnRender
- [ ] G1159 [L233](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Radar.cs#L233) protected override void OnRender
- [ ] G1160 [L252](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Radar.cs#L252) protected override void OnRender
- [ ] G1161 [L282](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Radar.cs#L282) public object? Convert
- [ ] G1162 [L283](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Radar.cs#L283) public object? ConvertBack
- [ ] G1163 [L300](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Radar.cs#L300) public FluentEase
- [ ] G1164 [L302](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Radar.cs#L302) static double Bezier
- [ ] G1165 [L304](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Radar.cs#L304) protected override double EaseInCore
- [ ] G1166 [L316](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Radar.cs#L316) protected override Freezable CreateInstanceCore
- [ ] G1167 [L329](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Radar.cs#L329) public static void FadeIn
- [ ] G1168 [L340](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Radar.cs#L340) public static void FadeOut
- [ ] G1169 [L358](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Radar.cs#L358) public static void Pop

### 事件 · app/client/RadarView.xaml

- [ ] G1170 [L121](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L121) Button node · Click → Node_Click
- [ ] G1171 [L121](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L121) Button node · MouseRightButtonUp → Node_RightClick
- [ ] G1172 [L121](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L121) Button node · DragEnter → Node_DragEnter
- [ ] G1173 [L121](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L121) Button node · DragOver → Node_DragOver
- [ ] G1174 [L121](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L121) Button node · DragLeave → Node_DragLeave
- [ ] G1175 [L121](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L121) Button node · Drop → Node_Drop
- [ ] G1176 [L189](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L189) Button {local:T accept} · Click → Accept_Click
- [ ] G1177 [L190](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L190) Button {local:T decline} · Click → Decline_Click
- [ ] G1178 [L378](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L378) Border row · MouseLeftButtonUp → ListRow_Click
- [ ] G1179 [L378](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L378) Border row · MouseRightButtonUp → Node_RightClick
- [ ] G1180 [L378](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L378) Border row · DragEnter → Node_DragEnter
- [ ] G1181 [L378](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L378) Border row · DragOver → Node_DragOver
- [ ] G1182 [L378](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L378) Border row · DragLeave → Node_DragLeave
- [ ] G1183 [L378](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L378) Border row · Drop → Node_Drop
- [ ] G1184 [L383](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L383) Button send · Click → Node_Click
- [ ] G1185 [L385](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L385) Button {local:T accept} · Click → Accept_Click
- [ ] G1186 [L386](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L386) Button {local:T decline} · Click → Decline_Click
- [ ] G1187 [L481](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L481) StackPanel tile · MouseLeftButtonUp → Tile_Click
- [ ] G1188 [L481](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L481) StackPanel tile · MouseRightButtonUp → Node_RightClick
- [ ] G1189 [L481](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L481) StackPanel tile · DragEnter → Node_DragEnter
- [ ] G1190 [L481](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L481) StackPanel tile · DragOver → Node_DragOver
- [ ] G1191 [L481](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L481) StackPanel tile · DragLeave → Node_DragLeave
- [ ] G1192 [L481](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L481) StackPanel tile · Drop → Node_Drop
- [ ] G1193 [L505](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L505) Button {local:T accept} · Click → Accept_Click
- [ ] G1194 [L507](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L507) Button {local:T decline} · Click → Decline_Click
- [ ] G1195 [L550](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L550) RadioButton RadarChoice · Checked → View_Checked
- [ ] G1196 [L552](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L552) RadioButton ListChoice · Checked → View_Checked
- [ ] G1197 [L554](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L554) RadioButton GridChoice · Checked → View_Checked
- [ ] G1198 [L565](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L565) Grid RadarLayer · SizeChanged → RadarLayer_SizeChanged
- [ ] G1199 [L597](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L597) Button HintButton · Click → HintButton_Click
- [ ] G1200 [L602](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L602) ScrollViewer ListLayer · VerticalScrollBarVisibility → Auto
- [ ] G1201 [L632](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L632) ScrollViewer · VerticalScrollBarVisibility → Auto
- [ ] G1202 [L649](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L649) Button DiscoverButton · Click → Discover_Click
- [ ] G1203 [L668](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L668) Button BlockedAction · Click → BlockedAction_Click
- [ ] G1204 [L669](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L669) Button BlockedReport · Click → Report_Click

### 控件 · app/client/RadarView.xaml

- [ ] G1205 [L64](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L64) BeginStoryboard spin · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1206 [L121](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L121) Button node · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1207 [L128](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L128) ScaleTransform grow · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1208 [L129](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L129) ScaleTransform enter · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1209 [L130](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L130) ScaleTransform pop · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1210 [L131](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L131) TranslateTransform shake · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1211 [L137](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L137) Ellipse AskGlow · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1212 [L138](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L138) ScaleTransform askBreath · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1213 [L140](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L140) Ellipse Glow · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1214 [L141](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L141) Ellipse Disc · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1215 [L142](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L142) Ellipse outcome · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1216 [L147](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L147) local:ProgressRing sendRing · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1217 [L148](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L148) TextBlock nodeGlyph · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1218 [L149](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L149) Image nodeArt · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1219 [L152](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L152) Path check · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1220 [L156](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L156) Ellipse wave · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1221 [L157](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L157) ScaleTransform waveScale · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1222 [L160](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L160) Border defaultBadge · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1223 [L170](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L170) TextBlock status · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1224 [L176](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L176) Canvas bubbleHost · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1225 [L177](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L177) Grid bubble · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1226 [L178](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L178) ScaleTransform bubbleScale · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1227 [L179](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L179) Path notchUp · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1228 [L181](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L181) Path notchDown · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1229 [L185](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L185) StackPanel asking · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1230 [L189](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L189) Button {local:T accept} · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1231 [L190](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L190) Button {local:T decline} · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1232 [L330](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L330) BeginStoryboard askPulse · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1233 [L378](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L378) Border row · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1234 [L383](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L383) Button send · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1235 [L384](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L384) StackPanel answer · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1236 [L385](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L385) Button {local:T accept} · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1237 [L386](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L386) Button {local:T decline} · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1238 [L388](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L388) TextBlock waiting · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1239 [L389](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L389) Border bar · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1240 [L392](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L392) Border inbar · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1241 [L395](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L395) StackPanel done · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1242 [L401](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L401) Ellipse listDisc · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1243 [L402](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L402) TextBlock listGlyph · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1244 [L404](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L404) Image listArt · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1245 [L409](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L409) TextBlock listStar · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1246 [L412](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L412) Border listDefaultTag · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1247 [L417](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L417) TextBlock listStatus · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1248 [L481](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L481) StackPanel tile · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1249 [L487](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L487) Ellipse tileDisc · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1250 [L488](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L488) TextBlock tileGlyph · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1251 [L490](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L490) Image tileArt · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1252 [L492](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L492) local:ProgressRing tileRing · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1253 [L494](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L494) TextBlock tileDone · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1254 [L500](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L500) TextBlock tileStatus · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1255 [L503](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L503) StackPanel tileAnswer · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1256 [L505](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L505) Button {local:T accept} · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1257 [L507](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L507) Button {local:T decline} · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1258 [L541](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L541) Grid Header · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1259 [L546](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L546) TextBlock Heading · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1260 [L548](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L548) Border ViewSwitch · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1261 [L550](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L550) RadioButton RadarChoice · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1262 [L552](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L552) RadioButton ListChoice · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1263 [L554](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L554) RadioButton GridChoice · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1264 [L561](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L561) Border Stage · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1265 [L565](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L565) Grid RadarLayer · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1266 [L578](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L578) Rectangle RadarOverlayRect · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1267 [L579](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L579) Canvas Rings · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1268 [L580](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L580) ItemsControl RadarItems · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1269 [L594](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L594) StackPanel Hint · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1270 [L595](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L595) TextBlock HintTitle · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1271 [L596](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L596) TextBlock HintText · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1272 [L597](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L597) Button HintButton · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1273 [L602](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L602) ScrollViewer ListLayer · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1274 [L603](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L603) ItemsControl ListItems · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1275 [L607](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L607) Grid GridLayer · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1276 [L620](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L620) TextBlock IdentityMark · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1277 [L625](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L625) TextBlock IdentityName · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1278 [L634](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L634) TextBlock GridEmpty · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1279 [L636](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L636) ItemsControl GridItems · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1280 [L649](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L649) Button DiscoverButton · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1281 [L659](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L659) StackPanel Blocked · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1282 [L662](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L662) TextBlock BlockedGlyph · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1283 [L664](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L664) TextBlock BlockedTitle · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1284 [L665](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L665) TextBlock BlockedText · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1285 [L668](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L668) Button BlockedAction · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1286 [L669](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L669) Button BlockedReport · 布局、所有可达状态、鼠标与键盘操作

### 样式动效 · app/client/RadarView.xaml

- [ ] G1287 [L42](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L42) &lt;Style.Triggers&gt;
- [ ] G1288 [L43](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L43) &lt;DataTrigger Binding=&quot;{Binding State}&quot; Value=&quot;asking&quot;&gt;
- [ ] G1289 [L44](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L44) &lt;DataTrigger Binding=&quot;{Binding State}&quot; Value=&quot;sending&quot;&gt;
- [ ] G1290 [L45](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L45) &lt;DataTrigger Binding=&quot;{Binding State}&quot; Value=&quot;finishing&quot;&gt;
- [ ] G1291 [L46](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L46) &lt;DataTrigger Binding=&quot;{Binding State}&quot; Value=&quot;sent&quot;&gt;
- [ ] G1292 [L47](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L47) &lt;DataTrigger Binding=&quot;{Binding State}&quot; Value=&quot;declined&quot;&gt;
- [ ] G1293 [L48](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L48) &lt;DataTrigger Binding=&quot;{Binding State}&quot; Value=&quot;cancelled&quot;&gt;
- [ ] G1294 [L49](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L49) &lt;DataTrigger Binding=&quot;{Binding State}&quot; Value=&quot;failed&quot;&gt;
- [ ] G1295 [L60](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L60) &lt;Style.Triggers&gt;
- [ ] G1296 [L61](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L61) &lt;DataTrigger Binding=&quot;{Binding State}&quot; Value=&quot;asking&quot;&gt;
- [ ] G1297 [L63](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L63) &lt;DataTrigger.EnterActions&gt;
- [ ] G1298 [L64](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L64) &lt;BeginStoryboard x:Name=&quot;spin&quot;&gt;
- [ ] G1299 [L65](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L65) &lt;Storyboard&gt;
- [ ] G1300 [L66](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L66) &lt;DoubleAnimation Storyboard.TargetProperty=&quot;(UIElement.RenderTransform).(RotateTransform.Angle)&quot; From=
- [ ] G1301 [L71](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L71) &lt;DataTrigger.ExitActions&gt;
- [ ] G1302 [L71](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L71) &lt;StopStoryboard BeginStoryboardName=&quot;spin&quot;/&gt;
- [ ] G1303 [L80](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L80) &lt;Style.Triggers&gt;
- [ ] G1304 [L81](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L81) &lt;DataTrigger Binding=&quot;{Binding State}&quot; Value=&quot;sending&quot;&gt;
- [ ] G1305 [L82](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L82) &lt;DataTrigger Binding=&quot;{Binding State}&quot; Value=&quot;finishing&quot;&gt;
- [ ] G1306 [L88](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L88) &lt;Style.Triggers&gt;
- [ ] G1307 [L89](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L89) &lt;DataTrigger Binding=&quot;{Binding State}&quot; Value=&quot;sent&quot;&gt;
- [ ] G1308 [L92](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L92) &lt;DataTrigger Binding=&quot;{Binding State}&quot; Value=&quot;declined&quot;&gt;
- [ ] G1309 [L95](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L95) &lt;DataTrigger Binding=&quot;{Binding State}&quot; Value=&quot;failed&quot;&gt;
- [ ] G1310 [L198](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L198) &lt;DataTemplate.Triggers&gt;
- [ ] G1311 [L199](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L199) &lt;DataTrigger Binding=&quot;{Binding IsDefault}&quot; Value=&quot;True&quot;&gt;
- [ ] G1312 [L203](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L203) &lt;EventTrigger SourceName=&quot;node&quot; RoutedEvent=&quot;FrameworkElement.Loaded&quot;&gt;
- [ ] G1313 [L204](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L204) &lt;BeginStoryboard&gt;
- [ ] G1314 [L205](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L205) &lt;Storyboard&gt;
- [ ] G1315 [L206](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L206) &lt;DoubleAnimation Storyboard.TargetName=&quot;node&quot; Storyboard.TargetProperty=&quot;Opacity&quot; From=&quot;0&quot; To=&quot;1&quot; Duration=&quot;0:0:0.25&quot;/&gt;
- [ ] G1316 [L207](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L207) &lt;DoubleAnimation Storyboard.TargetName=&quot;enter&quot; Storyboard.TargetProperty=&quot;ScaleX&quot; From=&quot;0.8&quot; To=&quot;1&quot; Duration=&quot;0:0:0.4&quot;&gt;
- [ ] G1317 [L208](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L208) &lt;DoubleAnimation.EasingFunction&gt;
- [ ] G1318 [L210](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L210) &lt;DoubleAnimation Storyboard.TargetName=&quot;enter&quot; Storyboard.TargetProperty=&quot;ScaleY&quot; From=&quot;0.8&quot; To=&quot;1&quot; Duration=&quot;0:0:0.4&quot;&gt;
- [ ] G1319 [L211](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L211) &lt;DoubleAnimation.EasingFunction&gt;
- [ ] G1320 [L216](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L216) &lt;Trigger SourceName=&quot;node&quot; Property=&quot;IsMouseOver&quot; Value=&quot;True&quot;&gt;
- [ ] G1321 [L217](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L217) &lt;Trigger.EnterActions&gt;
- [ ] G1322 [L218](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L218) &lt;BeginStoryboard&gt;
- [ ] G1323 [L219](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L219) &lt;Storyboard&gt;
- [ ] G1324 [L220](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L220) &lt;DoubleAnimation Storyboard.TargetName=&quot;grow&quot; Storyboard.TargetProperty=&quot;ScaleX&quot; To=&quot;1.05&quot; Duration=&quot;0:0:0.15&quot;/&gt;
- [ ] G1325 [L221](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L221) &lt;DoubleAnimation Storyboard.TargetName=&quot;grow&quot; Storyboard.TargetProperty=&quot;ScaleY&quot; To=&quot;1.05&quot; Duration=&quot;0:0:0.15&quot;/&gt;
- [ ] G1326 [L225](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L225) &lt;Trigger.ExitActions&gt;
- [ ] G1327 [L226](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L226) &lt;BeginStoryboard&gt;
- [ ] G1328 [L227](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L227) &lt;Storyboard&gt;
- [ ] G1329 [L228](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L228) &lt;DoubleAnimation Storyboard.TargetName=&quot;grow&quot; Storyboard.TargetProperty=&quot;ScaleX&quot; To=&quot;1&quot; Duration=&quot;0:0:0.15&quot;/&gt;
- [ ] G1330 [L229](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L229) &lt;DoubleAnimation Storyboard.TargetName=&quot;grow&quot; Storyboard.TargetProperty=&quot;ScaleY&quot; To=&quot;1&quot; Duration=&quot;0:0:0.15&quot;/&gt;
- [ ] G1331 [L235](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L235) &lt;DataTrigger Binding=&quot;{Binding State}&quot; Value=&quot;sending&quot;&gt;
- [ ] G1332 [L237](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L237) &lt;DataTrigger.EnterActions&gt;
- [ ] G1333 [L238](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L238) &lt;BeginStoryboard&gt;
- [ ] G1334 [L239](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L239) &lt;Storyboard&gt;
- [ ] G1335 [L240](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L240) &lt;DoubleAnimation Storyboard.TargetName=&quot;waveScale&quot; Storyboard.TargetProperty=&quot;ScaleX&quot; From=&quot;1&quot; To=&quot;1.7&quot; Duration=&quot;0:0:0.6&quot;&gt;
- [ ] G1336 [L241](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L241) &lt;DoubleAnimation.EasingFunction&gt;
- [ ] G1337 [L243](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L243) &lt;DoubleAnimation Storyboard.TargetName=&quot;waveScale&quot; Storyboard.TargetProperty=&quot;ScaleY&quot; From=&quot;1&quot; To=&quot;1.7&quot; Duration=&quot;0:0:0.6&quot;&gt;
- [ ] G1338 [L244](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L244) &lt;DoubleAnimation.EasingFunction&gt;
- [ ] G1339 [L246](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L246) &lt;DoubleAnimation Storyboard.TargetName=&quot;wave&quot; Storyboard.TargetProperty=&quot;Opacity&quot; From=&quot;0.6&quot; To=&quot;0&quot; Duration=&quot;0:0:0.6&quot;/&gt;
- [ ] G1340 [L253](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L253) &lt;DataTrigger Binding=&quot;{Binding State}&quot; Value=&quot;sent&quot;&gt;
- [ ] G1341 [L258](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L258) &lt;DataTrigger.EnterActions&gt;
- [ ] G1342 [L259](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L259) &lt;BeginStoryboard&gt;
- [ ] G1343 [L260](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L260) &lt;Storyboard&gt;
- [ ] G1344 [L261](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L261) &lt;DoubleAnimation Storyboard.TargetName=&quot;nodeGlyph&quot; Storyboard.TargetProperty=&quot;Opacity&quot; To=&quot;0&quot; Duration=&quot;0:0:0.12&quot;/&gt;
- [ ] G1345 [L262](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L262) &lt;DoubleAnimation Storyboard.TargetName=&quot;sendRing&quot; Storyboard.TargetProperty=&quot;Opacity&quot; From=&quot;1&quot; To=&quot;0&quot; Duration=&quot;0:0:0.24&quot;/&gt;
- [ ] G1346 [L263](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L263) &lt;DoubleAnimation Storyboard.TargetName=&quot;outcome&quot; Storyboard.TargetProperty=&quot;Opacity&quot; From=&quot;0.4&quot; To=&quot;1&quot; Duration=&quot;0:0:0.16&quot;/&gt;
- [ ] G1347 [L264](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L264) &lt;DoubleAnimation Storyboard.TargetName=&quot;check&quot; Storyboard.TargetProperty=&quot;StrokeDashOffset&quot; From=&quot;12&quot; To=&quot;0&quot; BeginTime=&quot;0:0:0.06&quot; Durat
- [ ] G1348 [L265](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L265) &lt;DoubleAnimation.EasingFunction&gt;
- [ ] G1349 [L267](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L267) &lt;DoubleAnimationUsingKeyFrames Storyboard.TargetName=&quot;pop&quot; Storyboard.TargetProperty=&quot;ScaleX&quot;&gt;
- [ ] G1350 [L268](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L268) &lt;EasingDoubleKeyFrame KeyTime=&quot;0:0:0.14&quot; Value=&quot;1.1&quot;&gt;
- [ ] G1351 [L268](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L268) &lt;EasingDoubleKeyFrame.EasingFunction&gt;
- [ ] G1352 [L269](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L269) &lt;EasingDoubleKeyFrame KeyTime=&quot;0:0:0.46&quot; Value=&quot;1&quot;&gt;
- [ ] G1353 [L269](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L269) &lt;EasingDoubleKeyFrame.EasingFunction&gt;
- [ ] G1354 [L271](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L271) &lt;DoubleAnimationUsingKeyFrames Storyboard.TargetName=&quot;pop&quot; Storyboard.TargetProperty=&quot;ScaleY&quot;&gt;
- [ ] G1355 [L272](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L272) &lt;EasingDoubleKeyFrame KeyTime=&quot;0:0:0.14&quot; Value=&quot;1.1&quot;&gt;
- [ ] G1356 [L272](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L272) &lt;EasingDoubleKeyFrame.EasingFunction&gt;
- [ ] G1357 [L273](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L273) &lt;EasingDoubleKeyFrame KeyTime=&quot;0:0:0.46&quot; Value=&quot;1&quot;&gt;
- [ ] G1358 [L273](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L273) &lt;EasingDoubleKeyFrame.EasingFunction&gt;
- [ ] G1359 [L275](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L275) &lt;DoubleAnimation Storyboard.TargetName=&quot;waveScale&quot; Storyboard.TargetProperty=&quot;ScaleX&quot; From=&quot;1&quot; To=&quot;1.8&quot; BeginTime=&quot;0:0:0.08&quot; Duration=&quot;
- [ ] G1360 [L276](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L276) &lt;DoubleAnimation.EasingFunction&gt;
- [ ] G1361 [L278](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L278) &lt;DoubleAnimation Storyboard.TargetName=&quot;waveScale&quot; Storyboard.TargetProperty=&quot;ScaleY&quot; From=&quot;1&quot; To=&quot;1.8&quot; BeginTime=&quot;0:0:0.08&quot; Duration=&quot;
- [ ] G1362 [L279](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L279) &lt;DoubleAnimation.EasingFunction&gt;
- [ ] G1363 [L281](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L281) &lt;DoubleAnimation Storyboard.TargetName=&quot;wave&quot; Storyboard.TargetProperty=&quot;Opacity&quot; From=&quot;0.7&quot; To=&quot;0&quot; BeginTime=&quot;0:0:0.08&quot; Duration=&quot;0:0:
- [ ] G1364 [L285](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L285) &lt;DataTrigger.ExitActions&gt;
- [ ] G1365 [L286](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L286) &lt;BeginStoryboard&gt;
- [ ] G1366 [L287](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L287) &lt;Storyboard&gt;
- [ ] G1367 [L288](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L288) &lt;DoubleAnimation Storyboard.TargetName=&quot;nodeGlyph&quot; Storyboard.TargetProperty=&quot;Opacity&quot; To=&quot;1&quot; Duration=&quot;0:0:0.15&quot;/&gt;
- [ ] G1368 [L289](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L289) &lt;DoubleAnimation Storyboard.TargetName=&quot;sendRing&quot; Storyboard.TargetProperty=&quot;Opacity&quot; To=&quot;1&quot; Duration=&quot;0:0:0&quot;/&gt;
- [ ] G1369 [L295](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L295) &lt;DataTrigger Binding=&quot;{Binding State}&quot; Value=&quot;declined&quot;&gt;
- [ ] G1370 [L296](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L296) &lt;DataTrigger.EnterActions&gt;
- [ ] G1371 [L297](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L297) &lt;BeginStoryboard&gt;
- [ ] G1372 [L298](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L298) &lt;Storyboard&gt;
- [ ] G1373 [L299](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L299) &lt;DoubleAnimationUsingKeyFrames Storyboard.TargetName=&quot;shake&quot; Storyboard.TargetProperty=&quot;X&quot; Duration=&quot;0:0:0.26&quot;&gt;
- [ ] G1374 [L300](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L300) &lt;LinearDoubleKeyFrame KeyTime=&quot;0:0:0.065&quot; Value=&quot;-4&quot;/&gt;
- [ ] G1375 [L301](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L301) &lt;LinearDoubleKeyFrame KeyTime=&quot;0:0:0.195&quot; Value=&quot;4&quot;/&gt;
- [ ] G1376 [L302](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L302) &lt;LinearDoubleKeyFrame KeyTime=&quot;0:0:0.26&quot; Value=&quot;0&quot;/&gt;
- [ ] G1377 [L309](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L309) &lt;MultiDataTrigger&gt;
- [ ] G1378 [L310](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L310) &lt;MultiDataTrigger.Conditions&gt;
- [ ] G1379 [L318](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L318) &lt;MultiDataTrigger.EnterActions&gt;
- [ ] G1380 [L319](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L319) &lt;BeginStoryboard&gt;
- [ ] G1381 [L320](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L320) &lt;Storyboard&gt;
- [ ] G1382 [L321](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L321) &lt;DoubleAnimation Storyboard.TargetName=&quot;bubble&quot; Storyboard.TargetProperty=&quot;Opacity&quot; From=&quot;0&quot; To=&quot;1&quot; Duration=&quot;0:0:0.2&quot;/&gt;
- [ ] G1383 [L322](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L322) &lt;DoubleAnimation Storyboard.TargetName=&quot;bubbleScale&quot; Storyboard.TargetProperty=&quot;ScaleX&quot; From=&quot;0.85&quot; To=&quot;1&quot; Duration=&quot;0:0:0.26&quot;&gt;
- [ ] G1384 [L323](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L323) &lt;DoubleAnimation.EasingFunction&gt;
- [ ] G1385 [L325](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L325) &lt;DoubleAnimation Storyboard.TargetName=&quot;bubbleScale&quot; Storyboard.TargetProperty=&quot;ScaleY&quot; From=&quot;0.85&quot; To=&quot;1&quot; Duration=&quot;0:0:0.26&quot;&gt;
- [ ] G1386 [L326](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L326) &lt;DoubleAnimation.EasingFunction&gt;
- [ ] G1387 [L330](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L330) &lt;BeginStoryboard x:Name=&quot;askPulse&quot;&gt;
- [ ] G1388 [L331](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L331) &lt;Storyboard RepeatBehavior=&quot;Forever&quot; AutoReverse=&quot;True&quot;&gt;
- [ ] G1389 [L332](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L332) &lt;DoubleAnimation Storyboard.TargetName=&quot;askBreath&quot; Storyboard.TargetProperty=&quot;ScaleX&quot; From=&quot;0.94&quot; To=&quot;1.1&quot; Duration=&quot;0:0:1.2&quot;&gt;
- [ ] G1390 [L333](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L333) &lt;DoubleAnimation.EasingFunction&gt;
- [ ] G1391 [L335](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L335) &lt;DoubleAnimation Storyboard.TargetName=&quot;askBreath&quot; Storyboard.TargetProperty=&quot;ScaleY&quot; From=&quot;0.94&quot; To=&quot;1.1&quot; Duration=&quot;0:0:1.2&quot;&gt;
- [ ] G1392 [L336](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L336) &lt;DoubleAnimation.EasingFunction&gt;
- [ ] G1393 [L341](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L341) &lt;MultiDataTrigger.ExitActions&gt;
- [ ] G1394 [L341](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L341) &lt;StopStoryboard BeginStoryboardName=&quot;askPulse&quot;/&gt;
- [ ] G1395 [L344](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L344) &lt;DataTrigger Binding=&quot;{Binding Ask.Receiving}&quot; Value=&quot;True&quot;&gt;
- [ ] G1396 [L352](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L352) &lt;DataTrigger Binding=&quot;{Binding HasArtIcon}&quot; Value=&quot;True&quot;&gt;
- [ ] G1397 [L356](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L356) &lt;DataTrigger Binding=&quot;{Binding State}&quot; Value=&quot;sent&quot;&gt;
- [ ] G1398 [L359](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L359) &lt;DataTrigger Binding=&quot;{Binding ConfirmCancel}&quot; Value=&quot;True&quot;&gt;
- [ ] G1399 [L421](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L421) &lt;DataTemplate.Triggers&gt;
- [ ] G1400 [L422](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L422) &lt;DataTrigger Binding=&quot;{Binding IsDefault}&quot; Value=&quot;True&quot;&gt;
- [ ] G1401 [L426](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L426) &lt;DataTrigger Binding=&quot;{Binding Unsupported}&quot; Value=&quot;True&quot;&gt;
- [ ] G1402 [L429](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L429) &lt;Trigger SourceName=&quot;row&quot; Property=&quot;IsMouseOver&quot; Value=&quot;True&quot;&gt;
- [ ] G1403 [L433](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L433) &lt;DataTrigger Binding=&quot;{Binding State}&quot; Value=&quot;asking&quot;&gt;
- [ ] G1404 [L437](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L437) &lt;DataTrigger Binding=&quot;{Binding State}&quot; Value=&quot;sending&quot;&gt;
- [ ] G1405 [L441](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L441) &lt;DataTrigger Binding=&quot;{Binding State}&quot; Value=&quot;finishing&quot;&gt;
- [ ] G1406 [L445](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L445) &lt;DataTrigger Binding=&quot;{Binding State}&quot; Value=&quot;sent&quot;&gt;
- [ ] G1407 [L448](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L448) &lt;DataTrigger Binding=&quot;{Binding Ask, Converter={x:Static local:IsSet.Instance}}&quot; Value=&quot;True&quot;&gt;
- [ ] G1408 [L453](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L453) &lt;DataTrigger Binding=&quot;{Binding Ask.Receiving}&quot; Value=&quot;True&quot;&gt;
- [ ] G1409 [L459](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L459) &lt;DataTrigger Binding=&quot;{Binding HasArtIcon}&quot; Value=&quot;True&quot;&gt;
- [ ] G1410 [L463](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L463) &lt;DataTrigger Binding=&quot;{Binding ConfirmCancel}&quot; Value=&quot;True&quot;&gt;
- [ ] G1411 [L511](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L511) &lt;DataTemplate.Triggers&gt;
- [ ] G1412 [L512](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L512) &lt;DataTrigger Binding=&quot;{Binding HasArtIcon}&quot; Value=&quot;True&quot;&gt;
- [ ] G1413 [L516](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L516) &lt;DataTrigger Binding=&quot;{Binding State}&quot; Value=&quot;sending&quot;&gt;
- [ ] G1414 [L520](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L520) &lt;DataTrigger Binding=&quot;{Binding State}&quot; Value=&quot;finishing&quot;&gt;
- [ ] G1415 [L523](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L523) &lt;DataTrigger Binding=&quot;{Binding State}&quot; Value=&quot;sent&quot;&gt;
- [ ] G1416 [L526](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L526) &lt;DataTrigger Binding=&quot;{Binding Ask, Converter={x:Static local:IsSet.Instance}}&quot; Value=&quot;True&quot;&gt;
- [ ] G1417 [L532](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L532) &lt;DataTrigger Binding=&quot;{Binding Busy}&quot; Value=&quot;True&quot;&gt;
- [ ] G1418 [L585](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L585) &lt;Style.Triggers&gt;
- [ ] G1419 [L586](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml#L586) &lt;DataTrigger Binding=&quot;{Binding Ask, Converter={x:Static local:IsSet.Instance}}&quot; Value=&quot;True&quot;&gt;

### 动态绑定 · app/client/RadarView.xaml.cs

- [ ] G1420 [L54](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L54) _armTimer.Tick += (_, _) =&gt; DisarmCancel();
- [ ] G1421 [L75](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L75) A.Model.Devices.CollectionChanged += OnDevices;
- [ ] G1422 [L76](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L76) A.Model.PropertyChanged += OnModel;
- [ ] G1423 [L77](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L77) A.Model.Requests.CollectionChanged += OnRequests;
- [ ] G1424 [L78](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L78) A.Model.Stored += OnStored;
- [ ] G1425 [L82](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L82) _host.PreviewMouseLeftButtonDown += OnHostPreviewMouseLeftButtonDown;
- [ ] G1426 [L83](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L83) _host.PreviewMouseRightButtonDown += OnHostPreviewMouseRightButtonDown;
- [ ] G1427 [L84](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L84) _host.PreviewKeyDown += OnHostPreviewKeyDown;
- [ ] G1428 [L196](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L196) foreach (var r in A.Model.Requests) if (_watched.Add(r)) r.PropertyChanged += OnRequest;
- [ ] G1429 [L255](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L255) _doneTimer.Tick += (_, _) =&gt; { _doneTimer!.Stop(); HubLook(false); HubReceiving(); };
- [ ] G1430 [L584](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L584) item.Click += (_, _) =&gt; { A.SetReceive(mode); UpdateDiscover(); };

### 动效调用 · app/client/RadarView.xaml.cs

- [ ] G1431 [L8](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L8) using System.Windows.Media.Animation;
- [ ] G1432 [L239](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L239) Motion.Pop(_hub);
- [ ] G1433 [L240](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L240) if (!Motion.Reduced)
- [ ] G1434 [L242](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L242) var ease = new FluentEase();
- [ ] G1435 [L244](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L244) _hubIcon.BeginAnimation(OpacityProperty, new DoubleAnimation(0, 1, TimeSpan.FromMilliseconds(200)));
- [ ] G1436 [L245](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L245) icon.BeginAnimation(ScaleTransform.ScaleXProperty, new DoubleAnimation(0.5, 1, TimeSpan.FromMilliseconds(320)) { EasingFunction = ease
- [ ] G1437 [L246](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L246) icon.BeginAnimation(ScaleTransform.ScaleYProperty, new DoubleAnimation(0.5, 1, TimeSpan.FromMilliseconds(320)) { EasingFunction = ease
- [ ] G1438 [L249](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L249) wave.BeginAnimation(ScaleTransform.ScaleXProperty, new DoubleAnimation(1, 1.8, t) { EasingFunction = ease });
- [ ] G1439 [L250](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L250) wave.BeginAnimation(ScaleTransform.ScaleYProperty, new DoubleAnimation(1, 1.8, t) { EasingFunction = ease });
- [ ] G1440 [L251](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L251) _hubWave.BeginAnimation(OpacityProperty, new DoubleAnimation(0.7, 0, t));
- [ ] G1441 [L283](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L283) Motion.FadeIn(ListChoice.IsChecked == true ? ListLayer : GridChoice.IsChecked == true ? GridLayer : RadarLayer, 8);
- [ ] G1442 [L340](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L340) Ripple(air == &quot;ready&quot; &amp;&amp; visible &amp;&amp; !Motion.Reduced);
- [ ] G1443 [L341](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L341) Breathe(air == &quot;ready&quot; &amp;&amp; visible &amp;&amp; !Motion.Reduced);
- [ ] G1444 [L413](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L413) scale.BeginAnimation(ScaleTransform.ScaleXProperty, null);
- [ ] G1445 [L414](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L414) scale.BeginAnimation(ScaleTransform.ScaleYProperty, null);
- [ ] G1446 [L415](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L415) _halo.BeginAnimation(OpacityProperty, null);
- [ ] G1447 [L416](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L416) foreach (var ring in new[] { _inner, _orbit }) ring.BeginAnimation(OpacityProperty, null);
- [ ] G1448 [L421](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L421) var ease = new SineEase { EasingMode = EasingMode.EaseInOut };
- [ ] G1449 [L422](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L422) DoubleAnimation Breath(double from, double to) =&gt;
- [ ] G1450 [L423](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L423) new(from, to, half) { AutoReverse = true, RepeatBehavior = RepeatBehavior.Forever, EasingFunction = ease };
- [ ] G1451 [L424](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L424) scale.BeginAnimation(ScaleTransform.ScaleXProperty, Breath(0.86, 1.14));
- [ ] G1452 [L425](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L425) scale.BeginAnimation(ScaleTransform.ScaleYProperty, Breath(0.86, 1.14));
- [ ] G1453 [L426](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L426) _halo.BeginAnimation(OpacityProperty, Breath(0.95, 0.35));
- [ ] G1454 [L427](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L427) foreach (var ring in new[] { _inner, _orbit }) ring.BeginAnimation(OpacityProperty, Breath(0.65, 1));
- [ ] G1455 [L446](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L446) r.BeginAnimation(OpacityProperty, null);
- [ ] G1456 [L447](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L447) scale.BeginAnimation(ScaleTransform.ScaleXProperty, null);
- [ ] G1457 [L448](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L448) scale.BeginAnimation(ScaleTransform.ScaleYProperty, null);
- [ ] G1458 [L453](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L453) var ease = new CubicEase { EasingMode = EasingMode.EaseOut };
- [ ] G1459 [L454](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L454) DoubleAnimation Grow() =&gt; new(0.26, 1, period)
- [ ] G1460 [L456](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L456) BeginTime = delay, RepeatBehavior = RepeatBehavior.Forever, EasingFunction = ease,
- [ ] G1461 [L458](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L458) scale.BeginAnimation(ScaleTransform.ScaleXProperty, Grow());
- [ ] G1462 [L459](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L459) scale.BeginAnimation(ScaleTransform.ScaleYProperty, Grow());
- [ ] G1463 [L460](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L460) r.BeginAnimation(OpacityProperty, new DoubleAnimation(0.26, 0, period)
- [ ] G1464 [L462](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L462) BeginTime = delay, RepeatBehavior = RepeatBehavior.Forever, EasingFunction = ease,
- [ ] G1465 [L471](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L471) turn.BeginAnimation(RotateTransform.AngleProperty, on &amp;&amp; !Motion.Reduced
- [ ] G1466 [L472](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L472) ? new DoubleAnimation(0, 360, TimeSpan.FromSeconds(1.6)) { RepeatBehavior = RepeatBehavior.Forever }
- [ ] G1467 [L674](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L674) grow.BeginAnimation(ScaleTransform.ScaleXProperty, new DoubleAnimation(to, TimeSpan.FromMilliseconds(150)));
- [ ] G1468 [L675](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L675) grow.BeginAnimation(ScaleTransform.ScaleYProperty, new DoubleAnimation(to, TimeSpan.FromMilliseconds(150)));

### 逻辑 · app/client/RadarView.xaml.cs

- [ ] G1469 [L51](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L51) public RadarView
- [ ] G1470 [L138](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L138) static Ellipse Ring
- [ ] G1471 [L140](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L140) static Ellipse NewRipple
- [ ] G1472 [L148](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L148) void BuildHub
- [ ] G1473 [L185](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L185) static bool HubLaptop
- [ ] G1474 [L192](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L192) void OnDevices
- [ ] G1475 [L194](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L194) void OnRequests
- [ ] G1476 [L201](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L201) void OnRequest
- [ ] G1477 [L207](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L207) public void RefreshThemeVisuals
- [ ] G1478 [L219](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L219) void HubLook
- [ ] G1479 [L235](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L235) void OnStored
- [ ] G1480 [L260](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L260) void HubReceiving
- [ ] G1481 [L267](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L267) void OnModel
- [ ] G1482 [L273](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L273) void View_Checked
- [ ] G1483 [L292](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L292) void Update
- [ ] G1484 [L345](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L345) void ShowBlocked
- [ ] G1485 [L347](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L347) var
- [ ] G1486 [L363](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L363) void BlockedAction_Click
- [ ] G1487 [L374](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L374) void HintButton_Click
- [ ] G1488 [L375](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L375) void Accept_Click
- [ ] G1489 [L376](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L376) void Decline_Click
- [ ] G1490 [L377](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L377) void Report_Click
- [ ] G1491 [L379](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L379) void RadarLayer_SizeChanged
- [ ] G1492 [L381](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L381) void Place
- [ ] G1493 [L387](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L387) void Circle
- [ ] G1494 [L406](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L406) void Breathe
- [ ] G1495 [L422](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L422) DoubleAnimation Breath
- [ ] G1496 [L435](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L435) void Ripple
- [ ] G1497 [L454](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L454) DoubleAnimation Grow
- [ ] G1498 [L467](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L467) void Spin
- [ ] G1499 [L478](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L478) void ArmCancel
- [ ] G1500 [L487](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L487) void DisarmCancel
- [ ] G1501 [L495](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L495) bool HandleTransferCancelClick
- [ ] G1502 [L510](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L510) void OnHostPreviewMouseLeftButtonDown
- [ ] G1503 [L520](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L520) void OnHostPreviewMouseRightButtonDown
- [ ] G1504 [L527](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L527) void OnHostPreviewKeyDown
- [ ] G1505 [L535](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L535) internal void DropFiles
- [ ] G1506 [L537](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L537) void Node_Click
- [ ] G1507 [L546](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L546) void Tile_Click
- [ ] G1508 [L556](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L556) void UpdateIdentity
- [ ] G1509 [L565](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L565) static string CurrentReceive
- [ ] G1510 [L568](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L568) void UpdateDiscover
- [ ] G1511 [L576](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L576) void Discover_Click
- [ ] G1512 [L580](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L580) void Add
- [ ] G1513 [L595](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L595) void ListRow_Click
- [ ] G1514 [L602](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L602) void Node_RightClick
- [ ] G1515 [L611](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L611) void Node_DragEnter
- [ ] G1516 [L612](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L612) void Node_DragLeave
- [ ] G1517 [L614](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L614) void Node_DragOver
- [ ] G1518 [L620](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L620) void Node_Drop
- [ ] G1519 [L629](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L629) static bool Accepts
- [ ] G1520 [L633](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L633) void Send
- [ ] G1521 [L654](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L654) static void Highlight
- [ ] G1522 [L679](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/RadarView.xaml.cs#L679) static FrameworkElement? Find

### 逻辑 · app/client/ReceiveFileClassifier.cs

- [ ] G1523 [L14](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ReceiveFileClassifier.cs#L14) void Add
- [ ] G1524 [L27](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ReceiveFileClassifier.cs#L27) static string Category
- [ ] G1525 [L31](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ReceiveFileClassifier.cs#L31) internal static HashSet&lt;string&gt; SpecialFolders
- [ ] G1526 [L68](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ReceiveFileClassifier.cs#L68) internal static string CategoryFolder
- [ ] G1527 [L89](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ReceiveFileClassifier.cs#L89) static string NumberedName
- [ ] G1528 [L105](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ReceiveFileClassifier.cs#L105) public static void Organize
- [ ] G1529 [L112](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ReceiveFileClassifier.cs#L112) static void MoveGroup

### 逻辑 · app/client/Relay.cs

- [ ] G1530 [L12](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Relay.cs#L12) public sealed record RelayEnd
- [ ] G1531 [L19](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Relay.cs#L19) public string Serialize
- [ ] G1532 [L21](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Relay.cs#L21) public static bool Supports
- [ ] G1533 [L24](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Relay.cs#L24) public static RelayEnd? Parse
- [ ] G1534 [L32](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Relay.cs#L32) public static RelayEnd FromDevice
- [ ] G1535 [L38](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Relay.cs#L38) public bool Same
- [ ] G1536 [L42](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Relay.cs#L42) public bool Is
- [ ] G1537 [L45](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Relay.cs#L45) public bool IsSender
- [ ] G1538 [L51](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Relay.cs#L51) public static string ProtocolLabel
- [ ] G1539 [L61](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Relay.cs#L61) public sealed record RelayRule
- [ ] G1540 [L63](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Relay.cs#L63) public RelayRuleData ToData
- [ ] G1541 [L65](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Relay.cs#L65) public static RelayRule? FromData
- [ ] G1542 [L77](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Relay.cs#L77) internal static
- [ ] G1543 [L89](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Relay.cs#L89) public static string ProtocolOf
- [ ] G1544 [L96](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Relay.cs#L96) public static List&lt;RelayRule&gt; Load
- [ ] G1545 [L99](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Relay.cs#L99) public static List&lt;RelayRuleData&gt; Save
- [ ] G1546 [L106](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Relay.cs#L106) public static bool? Add
- [ ] G1547 [L116](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Relay.cs#L116) public static string Blocker
- [ ] G1548 [L131](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Relay.cs#L131) public static List&lt;RelayRule&gt; Working
- [ ] G1549 [L138](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Relay.cs#L138) public static RelayEnd? TargetFor

### 事件 · app/client/SendWindow.xaml

- [ ] G1550 [L18](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SendWindow.xaml#L18) Button Close · Click → Close_Click
- [ ] G1551 [L41](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SendWindow.xaml#L41) Button PasteButton · Click → Paste_Click
- [ ] G1552 [L43](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SendWindow.xaml#L43) Button ClearButton · Click → Clear_Click
- [ ] G1553 [L55](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SendWindow.xaml#L55) Button DefaultAutoAction · Click → DefaultAutoAction_Click
- [ ] G1554 [L71](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SendWindow.xaml#L71) Button {local:T send.more} · Click → More_Click
- [ ] G1555 [L72](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SendWindow.xaml#L72) Button {local:T send.close} · Click → Close_Click

### 控件 · app/client/SendWindow.xaml

- [ ] G1556 [L1](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SendWindow.xaml#L1) Window · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1557 [L18](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SendWindow.xaml#L18) Button Close · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1558 [L23](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SendWindow.xaml#L23) local:AirDropMark SendAirMark · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1559 [L39](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SendWindow.xaml#L39) TextBlock CountText · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1560 [L41](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SendWindow.xaml#L41) Button PasteButton · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1561 [L43](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SendWindow.xaml#L43) Button ClearButton · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1562 [L47](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SendWindow.xaml#L47) TextBlock SummaryText · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1563 [L51](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SendWindow.xaml#L51) Border DefaultAutoBanner · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1564 [L55](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SendWindow.xaml#L55) Button DefaultAutoAction · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1565 [L57](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SendWindow.xaml#L57) TextBlock DefaultAutoIcon · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1566 [L59](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SendWindow.xaml#L59) TextBlock DefaultAutoText · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1567 [L64](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SendWindow.xaml#L64) local:RadarView Radar · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1568 [L71](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SendWindow.xaml#L71) Button {local:T send.more} · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1569 [L72](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SendWindow.xaml#L72) Button {local:T send.close} · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1570 [L74](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SendWindow.xaml#L74) TextBlock HintText · 布局、所有可达状态、鼠标与键盘操作

### 动态绑定 · app/client/SendWindow.xaml.cs

- [ ] G1571 [L33](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SendWindow.xaml.cs#L33) _defaultWaitTimer.Tick += (_, _) =&gt; PollDefaultAutoSend();
- [ ] G1572 [L34](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SendWindow.xaml.cs#L34) _autoCloseTimer.Tick += (_, _) =&gt;
- [ ] G1573 [L39](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SendWindow.xaml.cs#L39) A.Model.Files.CollectionChanged += OnChanged;
- [ ] G1574 [L40](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SendWindow.xaml.cs#L40) A.Model.Devices.CollectionChanged += OnDevicesChanged;
- [ ] G1575 [L93](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SendWindow.xaml.cs#L93) d.PropertyChanged += OnDeviceChanged;

### 逻辑 · app/client/SendWindow.xaml.cs

- [ ] G1576 [L26](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SendWindow.xaml.cs#L26) public SendWindow
- [ ] G1577 [L70](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SendWindow.xaml.cs#L70) void RefreshPaste
- [ ] G1578 [L72](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SendWindow.xaml.cs#L72) void Paste_Click
- [ ] G1579 [L74](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SendWindow.xaml.cs#L74) void OnPreviewKeyDown
- [ ] G1580 [L81](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SendWindow.xaml.cs#L81) bool PasteFromClipboard
- [ ] G1581 [L90](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SendWindow.xaml.cs#L90) void WatchDevice
- [ ] G1582 [L96](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SendWindow.xaml.cs#L96) void UnwatchDevice
- [ ] G1583 [L102](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SendWindow.xaml.cs#L102) void OnDevicesChanged
- [ ] G1584 [L112](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SendWindow.xaml.cs#L112) void OnDeviceChanged
- [ ] G1585 [L124](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SendWindow.xaml.cs#L124) public void BeginDefaultAutoSend
- [ ] G1586 [L140](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SendWindow.xaml.cs#L140) void PollDefaultAutoSend
- [ ] G1587 [L163](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SendWindow.xaml.cs#L163) bool CanAutoClose
- [ ] G1588 [L166](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SendWindow.xaml.cs#L166) void CheckAutoClose
- [ ] G1589 [L183](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SendWindow.xaml.cs#L183) void RefreshDefaultAutoBanner
- [ ] G1590 [L232](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SendWindow.xaml.cs#L232) void DefaultAutoAction_Click
- [ ] G1591 [L247](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SendWindow.xaml.cs#L247) public void RefreshThemeVisuals
- [ ] G1592 [L253](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SendWindow.xaml.cs#L253) void OnChanged
- [ ] G1593 [L255](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SendWindow.xaml.cs#L255) public void Refresh
- [ ] G1594 [L282](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SendWindow.xaml.cs#L282) static string Size
- [ ] G1595 [L287](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SendWindow.xaml.cs#L287) void More_Click
- [ ] G1596 [L288](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SendWindow.xaml.cs#L288) void Clear_Click
- [ ] G1597 [L296](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SendWindow.xaml.cs#L296) void Close_Click

### 动态绑定 · app/client/SettingsWindow.Store.cs

- [ ] G1598 [L54](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.Store.cs#L54) b.Checked += (_, _) =&gt; pick((string)b.DataContext);
- [ ] G1599 [L256](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.Store.cs#L256) b.Click += click;
- [ ] G1600 [L319](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.Store.cs#L319) enable.Click += (_, _) =&gt; SetPluginOn(m, enable.IsChecked == true);
- [ ] G1601 [L356](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.Store.cs#L356) toggle.Click += (_, _) =&gt;
- [ ] G1602 [L391](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.Store.cs#L391) enable.Click += (_, _) =&gt; SetPluginOn(m, enable.IsChecked == true);
- [ ] G1603 [L422](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.Store.cs#L422) box.Click += (_, _) =&gt; Save(s, box.IsChecked == true ? &quot;true&quot; : &quot;false&quot;);
- [ ] G1604 [L437](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.Store.cs#L437) combo.SelectionChanged += (_, _) =&gt; { if (combo.SelectedItem is ComboBoxItem { Tag: string value }) Save(s, value); };
- [ ] G1605 [L448](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.Store.cs#L448) pick.Click += (_, _) =&gt;
- [ ] G1606 [L463](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.Store.cs#L463) box.LostFocus += (_, _) =&gt; Save(s, box.Password);
- [ ] G1607 [L475](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.Store.cs#L475) box.LostFocus += (_, _) =&gt;
- [ ] G1608 [L761](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.Store.cs#L761) remove.Click += (_, _) =&gt; { A.Settings.StoreSources.Remove(repo); A.Settings.Save(); BuildOnline(reload: true); };

### 逻辑 · app/client/SettingsWindow.Store.cs

- [ ] G1609 [L26](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.Store.cs#L26) static IEnumerable&lt;StoreItem&gt; Catalog
- [ ] G1610 [L44](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.Store.cs#L44) static HashSet&lt;string&gt; InstalledModules
- [ ] G1611 [L46](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.Store.cs#L46) void FillCategories
- [ ] G1612 [L61](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.Store.cs#L61) void BuildStore
- [ ] G1613 [L64](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.Store.cs#L64) FillCategories
- [ ] G1614 [L68](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.Store.cs#L68) bool Shown
- [ ] G1615 [L100](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.Store.cs#L100) StoreEntry? UpdateOf
- [ ] G1616 [L103](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.Store.cs#L103) List&lt;StoreEntry&gt; Updates
- [ ] G1617 [L105](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.Store.cs#L105) void RefreshUpdates
- [ ] G1618 [L121](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.Store.cs#L121) async void PluginUpdateCheck_Click
- [ ] G1619 [L127](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.Store.cs#L127) ShowPluginStatus
- [ ] G1620 [L131](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.Store.cs#L131) async void PluginUpdateAll_Click
- [ ] G1621 [L137](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.Store.cs#L137) Task UpdatePlugins
- [ ] G1622 [L165](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.Store.cs#L165) static string? NewPermissions
- [ ] G1623 [L170](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.Store.cs#L170) async Task StoreWork
- [ ] G1624 [L195](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.Store.cs#L195) async Task ChangePlugins
- [ ] G1625 [L217](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.Store.cs#L217) Task UninstallPlugin
- [ ] G1626 [L224](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.Store.cs#L224) Border Card
- [ ] G1627 [L252](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.Store.cs#L252) Button StoreButton
- [ ] G1628 [L260](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.Store.cs#L260) FrameworkElement BuiltInCard
- [ ] G1629 [L295](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.Store.cs#L295) static
- [ ] G1630 [L307](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.Store.cs#L307) List&lt;string&gt; SourceBadges
- [ ] G1631 [L311](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.Store.cs#L311) FrameworkElement PluginCard
- [ ] G1632 [L326](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.Store.cs#L326) void SetPluginOn
- [ ] G1633 [L334](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.Store.cs#L334) static string PermissionText
- [ ] G1634 [L337](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.Store.cs#L337) FrameworkElement BrokenCard
- [ ] G1635 [L344](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.Store.cs#L344) Border PluginPermissionsCard
- [ ] G1636 [L382](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.Store.cs#L382) Border PluginSettingsCard
- [ ] G1637 [L404](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.Store.cs#L404) void Save
- [ ] G1638 [L508](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.Store.cs#L508) void BuildPluginProtocolCards
- [ ] G1639 [L517](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.Store.cs#L517) void RefreshPending
- [ ] G1640 [L527](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.Store.cs#L527) void StoreDiscard_Click
- [ ] G1641 [L529](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.Store.cs#L529) async void StoreApply_Click
- [ ] G1642 [L566](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.Store.cs#L566) internal void ClashTurnedOn
- [ ] G1643 [L573](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.Store.cs#L573) static void RunClashLink
- [ ] G1644 [L583](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.Store.cs#L583) void BuildOnline
- [ ] G1645 [L585](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.Store.cs#L585) FillCategories
- [ ] G1646 [L592](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.Store.cs#L592) async Task LoadOnline
- [ ] G1647 [L624](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.Store.cs#L624) void ShowOnline
- [ ] G1648 [L642](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.Store.cs#L642) FrameworkElement OnlineCard
- [ ] G1649 [L660](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.Store.cs#L660) FrameworkElement OnlineThemeCard
- [ ] G1650 [L686](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.Store.cs#L686) async Task ShowThemePreview
- [ ] G1651 [L711](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.Store.cs#L711) async Task InstallOnlineTheme
- [ ] G1652 [L742](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.Store.cs#L742) void UseTheme
- [ ] G1653 [L751](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.Store.cs#L751) static string SizeText
- [ ] G1654 [L753](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.Store.cs#L753) void BuildSources
- [ ] G1655 [L769](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.Store.cs#L769) void SourceAdd_Click
- [ ] G1656 [L783](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.Store.cs#L783) void OnlineRefresh_Click
- [ ] G1657 [L785](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.Store.cs#L785) Task InstallOnline
- [ ] G1658 [L814](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.Store.cs#L814) async void StoreFromFile_Click
- [ ] G1659 [L826](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.Store.cs#L826) void StoreSubmit_Click
- [ ] G1660 [L858](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.Store.cs#L858) public Task InstallPluginFile
- [ ] G1661 [L861](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.Store.cs#L861) async Task AskAndInstall
- [ ] G1662 [L887](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.Store.cs#L887) var
- [ ] G1663 [L925](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.Store.cs#L925) void ShowStoreMessage
- [ ] G1664 [L931](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.Store.cs#L931) void ShowPluginStatus
- [ ] G1665 [L937](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.Store.cs#L937) void ShowOnlineMessage
- [ ] G1666 [L940](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.Store.cs#L940) static void RestartNekodrop

### 事件 · app/client/SettingsWindow.xaml

- [ ] G1667 [L1](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L1) Window · PreviewDragOver → Window_PreviewDragOver
- [ ] G1668 [L1](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L1) Window · PreviewDragLeave → Window_PreviewDragLeave
- [ ] G1669 [L1](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L1) Window · PreviewDrop → Window_PreviewDrop
- [ ] G1670 [L34](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L34) Button Close · Click → Cancel_Click
- [ ] G1671 [L35](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L35) Button Minimize · Click → MacMin_Click
- [ ] G1672 [L36](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L36) Button Zoom · Click → MacZoom_Click
- [ ] G1673 [L42](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L42) Button WinCloseButton · Click → Cancel_Click
- [ ] G1674 [L54](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L54) RadioButton TabGeneral · Checked → Tab_Checked
- [ ] G1675 [L55](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L55) RadioButton TabNetwork · Checked → Tab_Checked
- [ ] G1676 [L56](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L56) RadioButton TabAppleId · Checked → Tab_Checked
- [ ] G1677 [L57](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L57) RadioButton TabMta · Checked → Tab_Checked
- [ ] G1678 [L58](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L58) RadioButton TabPlugins · Checked → Tab_Checked
- [ ] G1679 [L59](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L59) RadioButton TabStore · Checked → Tab_Checked
- [ ] G1680 [L60](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L60) RadioButton TabHardware · Checked → Tab_Checked
- [ ] G1681 [L61](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L61) RadioButton TabUpdates · Checked → Tab_Checked
- [ ] G1682 [L65](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L65) ScrollViewer · VerticalScrollBarVisibility → Auto
- [ ] G1683 [L86](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L86) Button {local:T main.change} · Click → Browse_Click
- [ ] G1684 [L136](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L136) Button ThemeRemoveButton · Click → RemoveTheme_Click
- [ ] G1685 [L138](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L138) Button {local:T set.themeImport} · Click → ImportTheme_Click
- [ ] G1686 [L140](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L140) Button {local:T set.themeFolder} · Click → OpenThemesFolder_Click
- [ ] G1687 [L188](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L188) Button HotkeyRecorder · Click → HotkeyRecorder_Click
- [ ] G1688 [L188](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L188) Button HotkeyRecorder · PreviewKeyDown → HotkeyRecorder_KeyDown
- [ ] G1689 [L188](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L188) Button HotkeyRecorder · LostKeyboardFocus → HotkeyRecorder_LostFocus
- [ ] G1690 [L193](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L193) Button {local:T set.hotkeyReset} · Click → HotkeyReset_Click
- [ ] G1691 [L209](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L209) CheckBox DragFloatBox · Checked → DragFloat_Changed
- [ ] G1692 [L219](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L219) RadioButton DockRight · Checked → DockEdited
- [ ] G1693 [L220](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L220) RadioButton DockLeft · Checked → DockEdited
- [ ] G1694 [L221](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L221) RadioButton DockTop · Checked → DockEdited
- [ ] G1695 [L222](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L222) RadioButton DockBottom · Checked → DockEdited
- [ ] G1696 [L243](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L243) Button DefaultClearBtn · Click → DefaultClear_Click
- [ ] G1697 [L250](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L250) Button DefaultAddBtn · Click → DefaultAdd_Click
- [ ] G1698 [L362](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L362) Button TrustedAdd · Click → TrustedAdd_Click
- [ ] G1699 [L376](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L376) CheckBox AppleIdOnBox · Checked → AppleIdOn_Changed
- [ ] G1700 [L404](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L404) Button SignInButton · Click → SignIn_Click
- [ ] G1701 [L406](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L406) Button {local:T aid.importMac} · Click → ImportMac_Click
- [ ] G1702 [L407](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L407) Button ContactsButton · Click → ImportContacts_Click
- [ ] G1703 [L409](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L409) Button ExportAppleIdLogButton · Click → ExportAppleIdLog_Click
- [ ] G1704 [L411](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L411) Button SignOutButton · Click → SignOut_Click
- [ ] G1705 [L440](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L440) Button XiaomiAccountButton · Click → XiaomiAccount_Click
- [ ] G1706 [L462](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L462) CheckBox MtaOnBox · Checked → MtaOn_Changed
- [ ] G1707 [L482](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L482) Button MtaDiagButton · Click → MtaDiag_Click
- [ ] G1708 [L496](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L496) CheckBox LocalSendOnBox · Checked → RelayInputs_Changed
- [ ] G1709 [L563](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L563) Button XiaomiAccountShortcutButton · Click → XiaomiAccount_Click
- [ ] G1710 [L566](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L566) Button XiaomiReceiveQrButton · Click → XiaomiPairing_Click
- [ ] G1711 [L570](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L570) Button XiaomiSystemSendButton · Click → XiaomiLyraSend_Click
- [ ] G1712 [L581](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L581) CheckBox MtaRelayBox · Checked → MtaRelay_Changed
- [ ] G1713 [L592](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L592) Canvas RelayFlow · SizeChanged → RelayFlow_SizeChanged
- [ ] G1714 [L606](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L606) Button {local:T relay.add} · Click → RelayAdd_Click
- [ ] G1715 [L607](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L607) Button {local:T relay.addBoth} · Click → RelayAddBoth_Click
- [ ] G1716 [L608](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L608) Button RelayScanButton · Click → RelayScan_Click
- [ ] G1717 [L643](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L643) Button CardApply · Click → CardApply_Click
- [ ] G1718 [L644](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L644) Button CardAuto · Click → CardAuto_Click
- [ ] G1719 [L712](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L712) Button {local:T tray.report} · Click → Report_Click
- [ ] G1720 [L725](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L725) Button PluginUpdateAll · Click → PluginUpdateAll_Click
- [ ] G1721 [L726](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L726) Button PluginUpdateCheck · Click → PluginUpdateCheck_Click
- [ ] G1722 [L736](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L736) Button StoreApplyButton · Click → StoreApply_Click
- [ ] G1723 [L738](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L738) Button {local:T store.discard} · Click → StoreDiscard_Click
- [ ] G1724 [L751](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L751) Button {local:T store.refresh} · Click → OnlineRefresh_Click
- [ ] G1725 [L759](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L759) Button {local:T store.fromFile} · Click → StoreFromFile_Click
- [ ] G1726 [L760](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L760) Button {local:T store.submit} · Click → StoreSubmit_Click
- [ ] G1727 [L770](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L770) Button {local:T store.source.add} · Click → SourceAdd_Click
- [ ] G1728 [L788](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L788) Button CheckNowButton · Click → CheckNow_Click
- [ ] G1729 [L800](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L800) Button OpenReleasesButton · Click → OpenReleases_Click
- [ ] G1730 [L859](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L859) Button {local:T set.cancel} · Click → Cancel_Click
- [ ] G1731 [L860](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L860) Button {local:T set.save} · Click → Save_Click

### 控件 · app/client/SettingsWindow.xaml

- [ ] G1732 [L1](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L1) Window · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1733 [L33](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L33) StackPanel MacLights · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1734 [L34](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L34) Button Close · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1735 [L35](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L35) Button Minimize · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1736 [L36](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L36) Button Zoom · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1737 [L38](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L38) StackPanel TitleCluster · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1738 [L42](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L42) Button WinCloseButton · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1739 [L54](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L54) RadioButton TabGeneral · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1740 [L55](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L55) RadioButton TabNetwork · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1741 [L56](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L56) RadioButton TabAppleId · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1742 [L57](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L57) RadioButton TabMta · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1743 [L58](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L58) RadioButton TabPlugins · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1744 [L59](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L59) RadioButton TabStore · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1745 [L60](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L60) RadioButton TabHardware · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1746 [L61](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L61) RadioButton TabUpdates · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1747 [L68](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L68) StackPanel PageGeneral · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1748 [L70](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L70) Border AdminHint · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1749 [L81](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L81) TextBox NameBox · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1750 [L86](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L86) Button {local:T main.change} · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1751 [L90](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L90) TextBlock FolderText · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1752 [L96](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L96) CheckBox SortReceivedFilesBox · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1753 [L102](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L102) ComboBox SortLanguageBox · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1754 [L108](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L108) ComboBox LanguageBox · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1755 [L123](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L123) Border ThemeCard · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1756 [L126](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L126) WrapPanel AccentPanel · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1757 [L136](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L136) Button ThemeRemoveButton · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1758 [L138](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L138) Button {local:T set.themeImport} · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1759 [L140](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L140) Button {local:T set.themeFolder} · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1760 [L143](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L143) TextBlock ThemeDropHint · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1761 [L153](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L153) RadioButton HubAuto · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1762 [L154](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L154) RadioButton HubDesktop · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1763 [L155](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L155) RadioButton HubLaptop · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1764 [L165](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L165) RadioButton TrayColour · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1765 [L166](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L166) RadioButton TrayMono · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1766 [L178](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L178) CheckBox StartupBox · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1767 [L183](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L183) CheckBox HotkeyBox · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1768 [L188](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L188) Button HotkeyRecorder · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1769 [L191](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L191) TextBlock HotkeyText · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1770 [L193](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L193) Button {local:T set.hotkeyReset} · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1771 [L201](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L201) CheckBox ShowSpeedBox · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1772 [L209](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L209) CheckBox DragFloatBox · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1773 [L216](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L216) DockPanel DragFloatDockRow · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1774 [L219](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L219) RadioButton DockRight · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1775 [L220](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L220) RadioButton DockLeft · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1776 [L221](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L221) RadioButton DockTop · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1777 [L222](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L222) RadioButton DockBottom · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1778 [L232](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L232) CheckBox FinderLookBox · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1779 [L243](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L243) Button DefaultClearBtn · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1780 [L250](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L250) Button DefaultAddBtn · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1781 [L252](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L252) ComboBox DefaultAddBox · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1782 [L254](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L254) StackPanel DefaultDevicesPanel · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1783 [L260](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L260) StackPanel PageNetwork · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1784 [L264](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L264) RadioButton ModeConcurrent · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1785 [L266](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L266) RadioButton ModeOnDemand · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1786 [L268](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L268) RadioButton ModeOff · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1787 [L272](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L272) CheckBox KeepMacBox · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1788 [L280](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L280) CheckBox QuickReleaseBox · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1789 [L290](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L290) RadioButton Idle15 · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1790 [L291](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L291) RadioButton Idle30 · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1791 [L292](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L292) RadioButton Idle60 · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1792 [L293](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L293) RadioButton Idle90 · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1793 [L308](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L308) RadioButton AutoAcceptOff · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1794 [L309](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L309) RadioButton AutoAcceptContacts · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1795 [L310](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L310) RadioButton AutoAcceptEveryone · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1796 [L324](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L324) RadioButton MediaCompatible · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1797 [L325](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L325) RadioButton MediaOriginal · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1798 [L335](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L335) CheckBox AutoConvertHeicBox · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1799 [L343](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L343) CheckBox AutoCopyTextBox · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1800 [L351](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L351) CheckBox PreserveTimestampsBox · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1801 [L362](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L362) Button TrustedAdd · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1802 [L364](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L364) TextBlock TrustedTitle · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1803 [L366](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L366) TextBlock TrustedEmpty · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1804 [L367](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L367) StackPanel TrustedList · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1805 [L373](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L373) StackPanel PageAppleId · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1806 [L376](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L376) CheckBox AppleIdOnBox · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1807 [L389](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L389) StackPanel AppleIdBody · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1808 [L393](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L393) RadioButton ReceiveEveryone · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1809 [L395](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L395) RadioButton ReceiveContacts · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1810 [L402](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L402) TextBlock IdentityText · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1811 [L404](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L404) Button SignInButton · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1812 [L406](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L406) Button {local:T aid.importMac} · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1813 [L407](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L407) Button ContactsButton · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1814 [L409](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L409) Button ExportAppleIdLogButton · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1815 [L411](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L411) Button SignOutButton · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1816 [L422](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L422) TextBox AppleIdClientInfoBox · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1817 [L424](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L424) TextBox AppleIdUserAgentBox · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1818 [L425](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L425) TextBlock AppleIdHeadersDefault · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1819 [L440](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L440) Button XiaomiAccountButton · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1820 [L452](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L452) TextBlock XiaomiAccountStatus · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1821 [L459](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L459) StackPanel PageMta · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1822 [L462](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L462) CheckBox MtaOnBox · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1823 [L472](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L472) TextBlock MtaShortName · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1824 [L476](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L476) StackPanel MtaBody · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1825 [L482](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L482) Button MtaDiagButton · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1826 [L483](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L483) TextBlock MtaDiagStatus · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1827 [L496](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L496) CheckBox LocalSendOnBox · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1828 [L512](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L512) CheckBox QuickShareOnBox · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1829 [L528](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L528) CheckBox HuaweiShareOnBox · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1830 [L544](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L544) CheckBox XiaomiShareOnBox · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1831 [L563](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L563) Button XiaomiAccountShortcutButton · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1832 [L566](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L566) Button XiaomiReceiveQrButton · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1833 [L570](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L570) Button XiaomiSystemSendButton · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1834 [L574](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L574) TextBlock XiaomiSystemSendHint · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1835 [L581](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L581) CheckBox MtaRelayBox · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1836 [L588](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L588) StackPanel RelayBody · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1837 [L592](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L592) Canvas RelayFlow · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1838 [L594](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L594) StackPanel RelayRuleList · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1839 [L601](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L601) ComboBox RelayFromBox · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1840 [L603](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L603) ComboBox RelayToBox · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1841 [L606](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L606) Button {local:T relay.add} · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1842 [L607](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L607) Button {local:T relay.addBoth} · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1843 [L608](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L608) Button RelayScanButton · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1844 [L610](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L610) TextBlock RelayStatus · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1845 [L612](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L612) DockPanel MtaKeepLocalRow · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1846 [L613](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L613) CheckBox MtaRelayKeepLocalBox · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1847 [L623](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L623) StackPanel PluginProtocolCards · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1848 [L627](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L627) StackPanel PageHardware · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1849 [L631](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L631) Border CardBadge · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1850 [L633](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L633) TextBlock CardBadgeText · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1851 [L637](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L637) TextBlock CardStatus · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1852 [L638](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L638) StackPanel CardManual · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1853 [L640](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L640) ComboBox CardBox · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1854 [L641](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L641) ComboBox ModelBox · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1855 [L643](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L643) Button CardApply · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1856 [L644](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L644) Button CardAuto · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1857 [L646](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L646) TextBlock CardError · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1858 [L653](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L653) TextBlock OptionsUnsupportedNote · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1859 [L656](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L656) CheckBox DataPlaneAccelBox · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1860 [L664](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L664) CheckBox StationWifi6Box · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1861 [L672](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L672) CheckBox CoexPlanBox · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1862 [L680](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L680) CheckBox FastUnlockBox · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1863 [L688](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L688) CheckBox HighThroughputBox · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1864 [L696](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L696) ComboBox PinChannelBox · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1865 [L712](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L712) Button {local:T tray.report} · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1866 [L719](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L719) StackPanel PagePlugins · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1867 [L724](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L724) WrapPanel PluginUpdateRow · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1868 [L725](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L725) Button PluginUpdateAll · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1869 [L726](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L726) Button PluginUpdateCheck · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1870 [L728](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L728) TextBlock PluginStatus · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1871 [L732](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L732) WrapPanel StoreCategories · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1872 [L734](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L734) Border StorePendingBar · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1873 [L736](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L736) Button StoreApplyButton · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1874 [L738](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L738) Button {local:T store.discard} · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1875 [L740](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L740) TextBlock StorePendingText · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1876 [L743](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L743) StackPanel StoreList · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1877 [L747](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L747) StackPanel PageStore · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1878 [L751](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L751) Button {local:T store.refresh} · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1879 [L759](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L759) Button {local:T store.fromFile} · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1880 [L760](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L760) Button {local:T store.submit} · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1881 [L762](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L762) TextBlock OnlineStatus · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1882 [L770](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L770) Button {local:T store.source.add} · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1883 [L772](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L772) TextBox SourceBox · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1884 [L774](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L774) StackPanel SourceList · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1885 [L778](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L778) WrapPanel OnlineCategories · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1886 [L780](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L780) StackPanel OnlineList · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1887 [L784](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L784) StackPanel PageUpdates · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1888 [L788](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L788) Button CheckNowButton · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1889 [L791](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L791) TextBlock VersionText · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1890 [L796](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L796) Border UpdateBox · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1891 [L800](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L800) Button OpenReleasesButton · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1892 [L802](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L802) TextBlock UpdateStatus · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1893 [L804](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L804) Border UpdateBarBox · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1894 [L805](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L805) local:Bar UpdateBar · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1895 [L811](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L811) CheckBox CheckUpdatesBox · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1896 [L815](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L815) CheckBox PreviewUpdatesBox · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1897 [L822](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L822) ComboBox UpdateSourceBox · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1898 [L830](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L830) CheckBox DeleteInstallerBox · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1899 [L840](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L840) RadioButton UpdateWindow · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1900 [L841](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L841) RadioButton UpdateTray · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1901 [L859](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L859) Button {local:T set.cancel} · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1902 [L860](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L860) Button {local:T set.save} · 布局、所有可达状态、鼠标与键盘操作
- [ ] G1903 [L862](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml#L862) TextBlock SavedText · 布局、所有可达状态、鼠标与键盘操作

### 动态绑定 · app/client/SettingsWindow.xaml.cs

- [ ] G1904 [L148](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L148) option.Checked += ModeEdited;
- [ ] G1905 [L149](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L149) option.Click += ModeEdited;
- [ ] G1906 [L190](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L190) A.Service.Reply += OnCardsReply;
- [ ] G1907 [L191](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L191) A.Model.Devices.CollectionChanged += OnDevicesListChanged;
- [ ] G1908 [L192](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L192) A.DefaultTargetsChanged += OnExternalDefaultTargetsChanged;
- [ ] G1909 [L296](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L296) rm.Click += (_, _) =&gt; RemoveCustomTheme(captured);
- [ ] G1910 [L301](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L301) rb.Checked += (_, _) =&gt; UpdateThemeRemoveButton();
- [ ] G1911 [L419](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L419) item.Click += (_, _) =&gt; { _trusted.Add(key); ShowTrusted(); };
- [ ] G1912 [L440](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L440) remove.Click += (_, _) =&gt; { _trusted.Remove(t); ShowTrusted(); };
- [ ] G1913 [L1044](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L1044) remove.Click += (_, _) =&gt;
- [ ] G1914 [L1168](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L1168) remove.Click += (_, _) =&gt; { _relayRules.Remove(rule); RelayStatus.Text = &quot;&quot;; ShowRelayRules(); };

### 逻辑 · app/client/SettingsWindow.xaml.cs

- [ ] G1915 [L28](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L28) void HideMissingModules
- [ ] G1916 [L45](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L45) static void HideCard
- [ ] G1917 [L53](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L53) static void HideRow
- [ ] G1918 [L61](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L61) public SettingsWindow
- [ ] G1919 [L204](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L204) void MacMin_Click
- [ ] G1920 [L205](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L205) void MacZoom_Click
- [ ] G1921 [L208](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L208) void SyncTitleBarChrome
- [ ] G1922 [L216](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L216) void ModeEdited
- [ ] G1923 [L217](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L217) void DockEdited
- [ ] G1924 [L219](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L219) void DragFloat_Changed
- [ ] G1925 [L227](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L227) void Tab_Checked
- [ ] G1926 [L249](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L249) void BuildAccents
- [ ] G1927 [L307](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L307) string ChosenAccent
- [ ] G1928 [L310](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L310) void UpdateThemeRemoveButton
- [ ] G1929 [L317](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L317) void SetThemeDropHighlight
- [ ] G1930 [L324](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L324) static string? SingleDroppedThemePath
- [ ] G1931 [L329](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L329) void Window_PreviewDragOver
- [ ] G1932 [L337](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L337) void Window_PreviewDragLeave
- [ ] G1933 [L339](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L339) void Window_PreviewDrop
- [ ] G1934 [L347](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L347) void ImportTheme_Click
- [ ] G1935 [L358](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L358) void InstallThemeNow
- [ ] G1936 [L370](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L370) void RemoveTheme_Click
- [ ] G1937 [L376](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L376) void RemoveCustomTheme
- [ ] G1938 [L393](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L393) void OpenThemesFolder_Click
- [ ] G1939 [L410](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L410) void TrustedAdd_Click
- [ ] G1940 [L431](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L431) void ShowTrusted
- [ ] G1941 [L453](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L453) void ShowCard
- [ ] G1942 [L467](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L467) void OnCardsReply
- [ ] G1943 [L496](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L496) void CardApply_Click
- [ ] G1944 [L507](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L507) void CardAuto_Click
- [ ] G1945 [L513](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L513) void Report_Click
- [ ] G1946 [L517](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L517) void Status
- [ ] G1947 [L528](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L528) static string FormatSpeed
- [ ] G1948 [L535](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L535) async void CheckNow_Click
- [ ] G1949 [L556](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L556) Status
- [ ] G1950 [L578](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L578) void OpenReleases_Click
- [ ] G1951 [L586](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L586) void Browse_Click
- [ ] G1952 [L594](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L594) async void Save_Click
- [ ] G1953 [L721](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L721) void Cancel_Click
- [ ] G1954 [L726](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L726) public void ShowReceive
- [ ] G1955 [L732](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L732) void AppleIdOn_Changed
- [ ] G1956 [L740](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L740) internal void ShowIdentity
- [ ] G1957 [L760](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L760) void IdentityChanged
- [ ] G1958 [L766](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L766) void SignIn_Click
- [ ] G1959 [L786](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L786) void ExportAppleIdLog_Click
- [ ] G1960 [L807](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L807) void ImportMac_Click
- [ ] G1961 [L815](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L815) void ImportContacts_Click
- [ ] G1962 [L831](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L831) void SignOut_Click
- [ ] G1963 [L841](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L841) void MtaOn_Changed
- [ ] G1964 [L848](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L848) void MtaRelay_Changed
- [ ] G1965 [L856](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L856) async void XiaomiPairing_Click
- [ ] G1966 [L884](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L884) void ShowXiaomiLyraStatus
- [ ] G1967 [L892](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L892) void XiaomiAccount_Click
- [ ] G1968 [L900](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L900) internal void SyncXiaomiFromSettings
- [ ] G1969 [L909](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L909) async void XiaomiLyraSend_Click
- [ ] G1970 [L964](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L964) sealed class DefaultChoice
- [ ] G1971 [L967](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L967) public override string ToString
- [ ] G1972 [L970](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L970) void OnDevicesListChanged
- [ ] G1973 [L976](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L976) void OnExternalDefaultTargetsChanged
- [ ] G1974 [L983](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L983) Settings PreviewDefaultSettings
- [ ] G1975 [L993](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L993) void FillDefaultChoices
- [ ] G1976 [L1021](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L1021) void ShowDefaultDevices
- [ ] G1977 [L1100](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L1100) void DefaultAdd_Click
- [ ] G1978 [L1108](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L1108) void DefaultClear_Click
- [ ] G1979 [L1116](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L1116) void RelayInputs_Changed
- [ ] G1980 [L1125](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L1125) sealed class RelayChoice
- [ ] G1981 [L1128](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L1128) public override string ToString
- [ ] G1982 [L1132](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L1132) Settings PreviewSettings
- [ ] G1983 [L1141](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L1141) void FillRelayChoices
- [ ] G1984 [L1144](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L1144) void Add
- [ ] G1985 [L1159](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L1159) void ShowRelayRules
- [ ] G1986 [L1184](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L1184) void RelayFlow_SizeChanged
- [ ] G1987 [L1190](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L1190) public void RefreshThemeVisuals
- [ ] G1988 [L1203](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L1203) void RenderRelayFlow
- [ ] G1989 [L1241](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L1241) void Label
- [ ] G1990 [L1260](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L1260) double RowY
- [ ] G1991 [L1265](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L1265) void Box
- [ ] G1992 [L1281](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L1281) void Arrow
- [ ] G1993 [L1325](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L1325) RelayRule? PickedRule
- [ ] G1994 [L1333](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L1333) void AddRelayRule
- [ ] G1995 [L1344](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L1344) void RelayAdd_Click
- [ ] G1996 [L1351](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L1351) void RelayAddBoth_Click
- [ ] G1997 [L1361](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L1361) async void RelayScan_Click
- [ ] G1998 [L1375](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L1375) async void MtaDiag_Click
- [ ] G1999 [L1416](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L1416) void ShowHotkey
- [ ] G2000 [L1418](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L1418) void HotkeyRecorder_Click
- [ ] G2001 [L1424](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L1424) void HotkeyRecorder_KeyDown
- [ ] G2002 [L1440](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L1440) void HotkeyRecorder_LostFocus
- [ ] G2003 [L1447](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SettingsWindow.xaml.cs#L1447) void HotkeyReset_Click

### 动态绑定 · app/client/Shell.cs

- [ ] G2004 [L444](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Shell.cs#L444) toast.Failed += (_, e) =&gt; Log?.Invoke($&quot;notification: Windows did not show it: 0x{e.ErrorCode.HResult:X8} {e.ErrorCode.Message}&quot;);

### 逻辑 · app/client/Shell.cs

- [ ] G2005 [L22](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Shell.cs#L22) public static void SetIdentity
- [ ] G2006 [L31](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Shell.cs#L31) public static void Register
- [ ] G2007 [L39](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Shell.cs#L39) Try
- [ ] G2008 [L46](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Shell.cs#L46) Try
- [ ] G2009 [L63](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Shell.cs#L63) static void RegisterStartup
- [ ] G2010 [L94](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Shell.cs#L94) static void Try
- [ ] G2011 [L100](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Shell.cs#L100) static void RegisterProtocol
- [ ] G2012 [L114](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Shell.cs#L114) static void RegisterPluginFiles
- [ ] G2013 [L135](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Shell.cs#L135) internal sealed record ContextMenuEnvironment
- [ ] G2014 [L145](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Shell.cs#L145) static IEnumerable&lt;Windows.ApplicationModel.Package&gt; MenuPackages
- [ ] G2015 [L149](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Shell.cs#L149) static string ReadExternalPath
- [ ] G2016 [L155](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Shell.cs#L155) static IReadOnlyList&lt;RegisteredMenuPackage&gt; ListRegisteredMenuPackages
- [ ] G2017 [L156](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Shell.cs#L156) MenuPackages
- [ ] G2018 [L160](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Shell.cs#L160) static string NormalizeDir
- [ ] G2019 [L167](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Shell.cs#L167) static bool PathsEqual
- [ ] G2020 [L174](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Shell.cs#L174) static bool HasShellFiles
- [ ] G2021 [L179](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Shell.cs#L179) static bool IsUpToDatePackage
- [ ] G2022 [L182](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Shell.cs#L182) static bool IsWorkingPackage
- [ ] G2023 [L185](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Shell.cs#L185) static void WriteClassicContextMenu
- [ ] G2024 [L203](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Shell.cs#L203) static void RemoveClassicContextMenu
- [ ] G2025 [L233](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Shell.cs#L233) static async Task RegisterContextMenuAsync
- [ ] G2026 [L275](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Shell.cs#L275) internal static async Task&lt;bool&gt; ReconcileContextMenuAsync
- [ ] G2027 [L364](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Shell.cs#L364) public static void Unregister
- [ ] G2028 [L389](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Shell.cs#L389) static void CreateShortcut
- [ ] G2029 [L401](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Shell.cs#L401) static string X
- [ ] G2030 [L410](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Shell.cs#L410) static void RegisterIdentity
- [ ] G2031 [L422](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Shell.cs#L422) internal static string? Blocked
- [ ] G2032 [L432](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Shell.cs#L432) static string? Show
- [ ] G2033 [L458](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Shell.cs#L458) public static void AskToast
- [ ] G2034 [L468](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Shell.cs#L468) Show
- [ ] G2035 [L484](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Shell.cs#L484) public static void UpdateToast
- [ ] G2036 [L486](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Shell.cs#L486) Show
- [ ] G2037 [L500](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Shell.cs#L500) public static void DoneToast
- [ ] G2038 [L503](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Shell.cs#L503) Show
- [ ] G2039 [L520](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Shell.cs#L520) public static void ReceivedToast
- [ ] G2040 [L536](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Shell.cs#L536) ? X
- [ ] G2041 [L560](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Shell.cs#L560) Show
- [ ] G2042 [L574](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Shell.cs#L574) public static string? PluginToast
- [ ] G2043 [L587](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Shell.cs#L587) public static void CopiedToast
- [ ] G2044 [L589](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Shell.cs#L589) Show
- [ ] G2045 [L606](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Shell.cs#L606) public static string[] ExplorerSelection
- [ ] G2046 [L636](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Shell.cs#L636) public static string[] SharedFiles
- [ ] G2047 [L666](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Shell.cs#L666) static string[] SharedPaths
- [ ] G2048 [L709](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Shell.cs#L709) internal static string PictureExtension
- [ ] G2049 [L717](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Shell.cs#L717) internal static string ShareFileName
- [ ] G2050 [L726](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Shell.cs#L726) internal static string WriteSharedUrls
- [ ] G2051 [L733](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Shell.cs#L733) internal static string WriteShared

### 事件 · app/client/SkinManga.xaml

- [ ] G2052 [L376](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L376) ToggleButton toggle · ClickMode → Press
- [ ] G2053 [L402](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L402) ScrollViewer · VerticalScrollBarVisibility → Auto

### 控件 · app/client/SkinManga.xaml

- [ ] G2054 [L48](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L48) Border focus · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2055 [L49](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L49) Border b · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2056 [L73](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L73) Border focus · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2057 [L74](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L74) Border step · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2058 [L77](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L77) Border b · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2059 [L81](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L81) Border shine · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2060 [L108](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L108) Border b · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2061 [L136](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L136) Border track · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2062 [L138](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L138) Ellipse knob · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2063 [L140](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L140) TranslateTransform move · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2064 [L142](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L142) Border focus · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2065 [L185](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L185) Border b · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2066 [L211](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L211) Border b · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2067 [L213](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L213) TextBlock g · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2068 [L253](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L253) Border step · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2069 [L256](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L256) Border b · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2070 [L260](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L260) Ellipse ring · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2071 [L261](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L261) Ellipse dot · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2072 [L304](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L304) Border b · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2073 [L306](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L306) ScrollViewer PART_ContentHost · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2074 [L326](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L326) Border b · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2075 [L328](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L328) ScrollViewer PART_ContentHost · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2076 [L348](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L348) Border b · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2077 [L376](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L376) ToggleButton toggle · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2078 [L380](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L380) Border b · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2079 [L442](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L442) Border bg · 布局、所有可达状态、鼠标与键盘操作

### 样式动效 · app/client/SkinManga.xaml

- [ ] G2080 [L54](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L54) &lt;ControlTemplate.Triggers&gt;
- [ ] G2081 [L55](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L55) &lt;Trigger Property=&quot;IsMouseOver&quot; Value=&quot;True&quot;&gt;
- [ ] G2082 [L56](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L56) &lt;Trigger Property=&quot;IsPressed&quot; Value=&quot;True&quot;&gt;
- [ ] G2083 [L57](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L57) &lt;Trigger Property=&quot;IsEnabled&quot; Value=&quot;False&quot;&gt;
- [ ] G2084 [L58](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L58) &lt;Trigger Property=&quot;IsKeyboardFocused&quot; Value=&quot;True&quot;&gt;
- [ ] G2085 [L83](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L83) &lt;ControlTemplate.Triggers&gt;
- [ ] G2086 [L84](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L84) &lt;Trigger Property=&quot;IsMouseOver&quot; Value=&quot;True&quot;&gt;
- [ ] G2087 [L85](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L85) &lt;Trigger Property=&quot;IsPressed&quot; Value=&quot;True&quot;&gt;
- [ ] G2088 [L86](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L86) &lt;Trigger Property=&quot;IsEnabled&quot; Value=&quot;False&quot;&gt;
- [ ] G2089 [L90](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L90) &lt;Trigger Property=&quot;IsKeyboardFocused&quot; Value=&quot;True&quot;&gt;
- [ ] G2090 [L111](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L111) &lt;ControlTemplate.Triggers&gt;
- [ ] G2091 [L112](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L112) &lt;Trigger Property=&quot;IsMouseOver&quot; Value=&quot;True&quot;&gt;
- [ ] G2092 [L116](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L116) &lt;Trigger Property=&quot;IsPressed&quot; Value=&quot;True&quot;&gt;
- [ ] G2093 [L117](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L117) &lt;Trigger Property=&quot;IsKeyboardFocused&quot; Value=&quot;True&quot;&gt;
- [ ] G2094 [L144](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L144) &lt;ControlTemplate.Triggers&gt;
- [ ] G2095 [L145](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L145) &lt;Trigger Property=&quot;IsChecked&quot; Value=&quot;True&quot;&gt;
- [ ] G2096 [L148](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L148) &lt;Trigger.EnterActions&gt;
- [ ] G2097 [L149](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L149) &lt;BeginStoryboard&gt;
- [ ] G2098 [L150](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L150) &lt;Storyboard&gt;
- [ ] G2099 [L151](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L151) &lt;DoubleAnimation Storyboard.TargetName=&quot;move&quot; Storyboard.TargetProperty=&quot;X&quot; To=&quot;18&quot; Duration=&quot;0:0:0.15&quot;&gt;
- [ ] G2100 [L152](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L152) &lt;DoubleAnimation.EasingFunction&gt;
- [ ] G2101 [L157](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L157) &lt;Trigger.ExitActions&gt;
- [ ] G2102 [L158](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L158) &lt;BeginStoryboard&gt;
- [ ] G2103 [L159](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L159) &lt;Storyboard&gt;
- [ ] G2104 [L160](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L160) &lt;DoubleAnimation Storyboard.TargetName=&quot;move&quot; Storyboard.TargetProperty=&quot;X&quot; To=&quot;0&quot; Duration=&quot;0:0:0.15&quot;&gt;
- [ ] G2105 [L161](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L161) &lt;DoubleAnimation.EasingFunction&gt;
- [ ] G2106 [L167](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L167) &lt;Trigger Property=&quot;IsKeyboardFocused&quot; Value=&quot;True&quot;&gt;
- [ ] G2107 [L168](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L168) &lt;Trigger Property=&quot;IsEnabled&quot; Value=&quot;False&quot;&gt;
- [ ] G2108 [L188](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L188) &lt;ControlTemplate.Triggers&gt;
- [ ] G2109 [L189](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L189) &lt;Trigger Property=&quot;IsChecked&quot; Value=&quot;True&quot;&gt;
- [ ] G2110 [L194](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L194) &lt;Trigger Property=&quot;IsMouseOver&quot; Value=&quot;True&quot;&gt;
- [ ] G2111 [L195](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L195) &lt;Trigger Property=&quot;IsKeyboardFocused&quot; Value=&quot;True&quot;&gt;
- [ ] G2112 [L218](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L218) &lt;ControlTemplate.Triggers&gt;
- [ ] G2113 [L219](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L219) &lt;Trigger Property=&quot;Tag&quot; Value=&quot;{x:Null}&quot;&gt;
- [ ] G2114 [L220](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L220) &lt;Trigger Property=&quot;IsChecked&quot; Value=&quot;True&quot;&gt;
- [ ] G2115 [L225](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L225) &lt;Trigger Property=&quot;IsKeyboardFocused&quot; Value=&quot;True&quot;&gt;
- [ ] G2116 [L229](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L229) &lt;Trigger Property=&quot;IsEnabled&quot; Value=&quot;False&quot;&gt;
- [ ] G2117 [L270](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L270) &lt;ControlTemplate.Triggers&gt;
- [ ] G2118 [L271](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L271) &lt;Trigger Property=&quot;IsChecked&quot; Value=&quot;True&quot;&gt;
- [ ] G2119 [L278](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L278) &lt;Trigger Property=&quot;IsMouseOver&quot; Value=&quot;True&quot;&gt;
- [ ] G2120 [L281](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L281) &lt;MultiTrigger&gt;
- [ ] G2121 [L282](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L282) &lt;MultiTrigger.Conditions&gt;
- [ ] G2122 [L288](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L288) &lt;Trigger Property=&quot;IsKeyboardFocused&quot; Value=&quot;True&quot;&gt;
- [ ] G2123 [L308](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L308) &lt;ControlTemplate.Triggers&gt;
- [ ] G2124 [L309](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L309) &lt;Trigger Property=&quot;IsKeyboardFocused&quot; Value=&quot;True&quot;&gt;
- [ ] G2125 [L330](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L330) &lt;ControlTemplate.Triggers&gt;
- [ ] G2126 [L331](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L331) &lt;Trigger Property=&quot;IsKeyboardFocused&quot; Value=&quot;True&quot;&gt;
- [ ] G2127 [L352](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L352) &lt;ControlTemplate.Triggers&gt;
- [ ] G2128 [L353](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L353) &lt;Trigger Property=&quot;IsHighlighted&quot; Value=&quot;True&quot;&gt;
- [ ] G2129 [L357](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L357) &lt;Trigger Property=&quot;IsSelected&quot; Value=&quot;True&quot;&gt;
- [ ] G2130 [L382](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L382) &lt;ControlTemplate.Triggers&gt;
- [ ] G2131 [L383](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L383) &lt;Trigger Property=&quot;IsMouseOver&quot; Value=&quot;True&quot;&gt;
- [ ] G2132 [L384](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L384) &lt;Trigger Property=&quot;IsChecked&quot; Value=&quot;True&quot;&gt;
- [ ] G2133 [L451](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L451) &lt;ControlTemplate.Triggers&gt;
- [ ] G2134 [L452](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SkinManga.xaml#L452) &lt;Trigger Property=&quot;IsHighlighted&quot; Value=&quot;True&quot;&gt;

### 动态绑定 · app/client/SmoothScroll.cs

- [ ] G2135 [L95](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SmoothScroll.cs#L95) if (!_hooked) { CompositionTarget.Rendering += OnFrame; _hooked = true; }

### 动效调用 · app/client/SmoothScroll.cs

- [ ] G2136 [L15](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SmoothScroll.cs#L15) static class SmoothScroll
- [ ] G2137 [L85](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SmoothScroll.cs#L85) if (!SystemParameters.ClientAreaAnimation)
- [ ] G2138 [L95](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SmoothScroll.cs#L95) if (!_hooked) { CompositionTarget.Rendering += OnFrame; _hooked = true; }
- [ ] G2139 [L100](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SmoothScroll.cs#L100) var now = e is RenderingEventArgs r ? r.RenderingTime : TimeSpan.Zero;
- [ ] G2140 [L118](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SmoothScroll.cs#L118) if (Active.Count == 0) { CompositionTarget.Rendering -= OnFrame; _hooked = false; }

### 逻辑 · app/client/SmoothScroll.cs

- [ ] G2141 [L34](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SmoothScroll.cs#L34) public static void Register
- [ ] G2142 [L47](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SmoothScroll.cs#L47) static void Stop
- [ ] G2143 [L57](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SmoothScroll.cs#L57) static bool Mine
- [ ] G2144 [L60](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SmoothScroll.cs#L60) static void OnLoaded
- [ ] G2145 [L69](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SmoothScroll.cs#L69) static void OnBoundaryFeedback
- [ ] G2146 [L75](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SmoothScroll.cs#L75) static void OnMouseWheel
- [ ] G2147 [L98](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/SmoothScroll.cs#L98) static void OnFrame

### 事件 · app/client/Styles.xaml

- [ ] G2148 [L420](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L420) ToggleButton toggle · ClickMode → Press
- [ ] G2149 [L440](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L440) ScrollViewer · VerticalScrollBarVisibility → Auto

### 控件 · app/client/Styles.xaml

- [ ] G2150 [L81](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L81) Border focus · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2151 [L82](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L82) Border b · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2152 [L106](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L106) Border focus · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2153 [L107](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L107) Border b · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2154 [L110](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L110) Border shine · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2155 [L133](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L133) TextBlock t · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2156 [L159](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L159) Border b · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2157 [L184](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L184) Border track · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2158 [L185](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L185) Ellipse knob · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2159 [L186](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L186) TranslateTransform move · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2160 [L188](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L188) Border focus · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2161 [L232](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L232) Border b · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2162 [L258](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L258) Border b · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2163 [L260](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L260) TextBlock g · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2164 [L300](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L300) Border b · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2165 [L303](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L303) Ellipse ring · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2166 [L304](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L304) Ellipse dot · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2167 [L336](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L336) Ellipse ring · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2168 [L357](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L357) Border b · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2169 [L358](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L358) ScrollViewer PART_ContentHost · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2170 [L378](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L378) Border b · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2171 [L379](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L379) ScrollViewer PART_ContentHost · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2172 [L400](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L400) Border b · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2173 [L420](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L420) ToggleButton toggle · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2174 [L424](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L424) Border b · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2175 [L459](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L459) Track PART_Track · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2176 [L481](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L481) Track PART_Track · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2177 [L521](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L521) Border bg · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2178 [L555](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L555) Border b · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2179 [L591](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L591) TextBlock glyph · 布局、所有可达状态、鼠标与键盘操作

### 样式动效 · app/client/Styles.xaml

- [ ] G2180 [L87](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L87) &lt;ControlTemplate.Triggers&gt;
- [ ] G2181 [L88](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L88) &lt;Trigger Property=&quot;IsMouseOver&quot; Value=&quot;True&quot;&gt;
- [ ] G2182 [L89](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L89) &lt;Trigger Property=&quot;IsPressed&quot; Value=&quot;True&quot;&gt;
- [ ] G2183 [L90](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L90) &lt;Trigger Property=&quot;IsEnabled&quot; Value=&quot;False&quot;&gt;
- [ ] G2184 [L91](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L91) &lt;Trigger Property=&quot;IsKeyboardFocused&quot; Value=&quot;True&quot;&gt;
- [ ] G2185 [L112](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L112) &lt;ControlTemplate.Triggers&gt;
- [ ] G2186 [L113](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L113) &lt;Trigger Property=&quot;IsMouseOver&quot; Value=&quot;True&quot;&gt;
- [ ] G2187 [L114](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L114) &lt;Trigger Property=&quot;IsPressed&quot; Value=&quot;True&quot;&gt;
- [ ] G2188 [L115](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L115) &lt;Trigger Property=&quot;IsEnabled&quot; Value=&quot;False&quot;&gt;
- [ ] G2189 [L116](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L116) &lt;Trigger Property=&quot;IsKeyboardFocused&quot; Value=&quot;True&quot;&gt;
- [ ] G2190 [L135](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L135) &lt;ControlTemplate.Triggers&gt;
- [ ] G2191 [L136](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L136) &lt;Trigger Property=&quot;IsMouseOver&quot; Value=&quot;True&quot;&gt;
- [ ] G2192 [L137](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L137) &lt;Trigger Property=&quot;IsKeyboardFocused&quot; Value=&quot;True&quot;&gt;
- [ ] G2193 [L162](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L162) &lt;ControlTemplate.Triggers&gt;
- [ ] G2194 [L163](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L163) &lt;Trigger Property=&quot;IsMouseOver&quot; Value=&quot;True&quot;&gt;
- [ ] G2195 [L164](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L164) &lt;Trigger Property=&quot;IsPressed&quot; Value=&quot;True&quot;&gt;
- [ ] G2196 [L165](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L165) &lt;Trigger Property=&quot;IsKeyboardFocused&quot; Value=&quot;True&quot;&gt;
- [ ] G2197 [L190](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L190) &lt;ControlTemplate.Triggers&gt;
- [ ] G2198 [L191](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L191) &lt;Trigger Property=&quot;IsChecked&quot; Value=&quot;True&quot;&gt;
- [ ] G2199 [L195](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L195) &lt;Trigger.EnterActions&gt;
- [ ] G2200 [L196](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L196) &lt;BeginStoryboard&gt;
- [ ] G2201 [L197](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L197) &lt;Storyboard&gt;
- [ ] G2202 [L198](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L198) &lt;DoubleAnimation Storyboard.TargetName=&quot;move&quot; Storyboard.TargetProperty=&quot;X&quot; To=&quot;18&quot; Duration=&quot;0:0:0.15&quot;&gt;
- [ ] G2203 [L199](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L199) &lt;DoubleAnimation.EasingFunction&gt;
- [ ] G2204 [L204](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L204) &lt;Trigger.ExitActions&gt;
- [ ] G2205 [L205](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L205) &lt;BeginStoryboard&gt;
- [ ] G2206 [L206](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L206) &lt;Storyboard&gt;
- [ ] G2207 [L207](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L207) &lt;DoubleAnimation Storyboard.TargetName=&quot;move&quot; Storyboard.TargetProperty=&quot;X&quot; To=&quot;0&quot; Duration=&quot;0:0:0.15&quot;&gt;
- [ ] G2208 [L208](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L208) &lt;DoubleAnimation.EasingFunction&gt;
- [ ] G2209 [L214](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L214) &lt;Trigger Property=&quot;IsKeyboardFocused&quot; Value=&quot;True&quot;&gt;
- [ ] G2210 [L215](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L215) &lt;Trigger Property=&quot;IsEnabled&quot; Value=&quot;False&quot;&gt;
- [ ] G2211 [L235](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L235) &lt;ControlTemplate.Triggers&gt;
- [ ] G2212 [L236](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L236) &lt;Trigger Property=&quot;IsChecked&quot; Value=&quot;True&quot;&gt;
- [ ] G2213 [L241](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L241) &lt;Trigger Property=&quot;IsMouseOver&quot; Value=&quot;True&quot;&gt;
- [ ] G2214 [L242](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L242) &lt;Trigger Property=&quot;IsKeyboardFocused&quot; Value=&quot;True&quot;&gt;
- [ ] G2215 [L265](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L265) &lt;ControlTemplate.Triggers&gt;
- [ ] G2216 [L266](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L266) &lt;Trigger Property=&quot;Tag&quot; Value=&quot;{x:Null}&quot;&gt;
- [ ] G2217 [L267](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L267) &lt;Trigger Property=&quot;IsChecked&quot; Value=&quot;True&quot;&gt;
- [ ] G2218 [L272](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L272) &lt;Trigger Property=&quot;IsKeyboardFocused&quot; Value=&quot;True&quot;&gt;
- [ ] G2219 [L276](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L276) &lt;Trigger Property=&quot;IsEnabled&quot; Value=&quot;False&quot;&gt;
- [ ] G2220 [L312](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L312) &lt;ControlTemplate.Triggers&gt;
- [ ] G2221 [L313](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L313) &lt;Trigger Property=&quot;IsChecked&quot; Value=&quot;True&quot;&gt;
- [ ] G2222 [L319](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L319) &lt;Trigger Property=&quot;IsMouseOver&quot; Value=&quot;True&quot;&gt;
- [ ] G2223 [L320](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L320) &lt;Trigger Property=&quot;IsKeyboardFocused&quot; Value=&quot;True&quot;&gt;
- [ ] G2224 [L339](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L339) &lt;ControlTemplate.Triggers&gt;
- [ ] G2225 [L340](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L340) &lt;Trigger Property=&quot;IsChecked&quot; Value=&quot;True&quot;&gt;
- [ ] G2226 [L341](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L341) &lt;Trigger Property=&quot;IsKeyboardFocused&quot; Value=&quot;True&quot;&gt;
- [ ] G2227 [L360](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L360) &lt;ControlTemplate.Triggers&gt;
- [ ] G2228 [L361](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L361) &lt;Trigger Property=&quot;IsKeyboardFocused&quot; Value=&quot;True&quot;&gt;
- [ ] G2229 [L381](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L381) &lt;ControlTemplate.Triggers&gt;
- [ ] G2230 [L382](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L382) &lt;Trigger Property=&quot;IsKeyboardFocused&quot; Value=&quot;True&quot;&gt;
- [ ] G2231 [L403](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L403) &lt;ControlTemplate.Triggers&gt;
- [ ] G2232 [L404](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L404) &lt;Trigger Property=&quot;IsHighlighted&quot; Value=&quot;True&quot;&gt;
- [ ] G2233 [L405](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L405) &lt;Trigger Property=&quot;IsSelected&quot; Value=&quot;True&quot;&gt;
- [ ] G2234 [L425](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L425) &lt;ControlTemplate.Triggers&gt;
- [ ] G2235 [L426](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L426) &lt;Trigger Property=&quot;IsMouseOver&quot; Value=&quot;True&quot;&gt;
- [ ] G2236 [L473](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L473) &lt;Style.Triggers&gt;
- [ ] G2237 [L474](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L474) &lt;Trigger Property=&quot;Orientation&quot; Value=&quot;Horizontal&quot;&gt;
- [ ] G2238 [L529](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L529) &lt;ControlTemplate.Triggers&gt;
- [ ] G2239 [L530](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L530) &lt;Trigger Property=&quot;IsHighlighted&quot; Value=&quot;True&quot;&gt;
- [ ] G2240 [L563](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L563) &lt;ControlTemplate.Triggers&gt;
- [ ] G2241 [L564](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L564) &lt;Trigger Property=&quot;IsMouseOver&quot; Value=&quot;True&quot;&gt;
- [ ] G2242 [L568](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L568) &lt;Trigger Property=&quot;IsKeyboardFocused&quot; Value=&quot;True&quot;&gt;
- [ ] G2243 [L595](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L595) &lt;ControlTemplate.Triggers&gt;
- [ ] G2244 [L596](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L596) &lt;Trigger Property=&quot;IsMouseOver&quot; Value=&quot;True&quot;&gt;
- [ ] G2245 [L597](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L597) &lt;Trigger Property=&quot;IsPressed&quot; Value=&quot;True&quot;&gt;
- [ ] G2246 [L598](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Styles.xaml#L598) &lt;Trigger Property=&quot;IsEnabled&quot; Value=&quot;False&quot;&gt;

### 逻辑 · app/client/TExtension.cs

- [ ] G2247 [L8](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/TExtension.cs#L8) public sealed class TExtension
- [ ] G2248 [L10](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/TExtension.cs#L10) public TExtension
- [ ] G2249 [L12](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/TExtension.cs#L12) public override object ProvideValue

### 逻辑 · app/client/Theme.cs

- [ ] G2250 [L19](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L19) public sealed record ThemeState
- [ ] G2251 [L42](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L42) public sealed record ThemeAccentSpec
- [ ] G2252 [L50](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L50) public sealed record ThemeMetricsSpec
- [ ] G2253 [L59](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L59) public sealed record ThemeChromeSpec
- [ ] G2254 [L66](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L66) public sealed record ThemeGeometrySpec
- [ ] G2255 [L79](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L79) public sealed record ThemeImageSpec
- [ ] G2256 [L86](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L86) public sealed record ThemeArtSpec
- [ ] G2257 [L104](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L104) public ThemeArtResources
- [ ] G2258 [L121](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L121) public ImageSource? DeviceIcon
- [ ] G2259 [L175](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L175) public string DisplayName
- [ ] G2260 [L178](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L178) public string DisplayDescription
- [ ] G2261 [L181](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L181) static string PickLocalized
- [ ] G2262 [L296](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L296) public static void ReloadCustomThemes
- [ ] G2263 [L302](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L302) public static ThemeDefinition? Find
- [ ] G2264 [L308](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L308) public static bool IsThemeFile
- [ ] G2265 [L315](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L315) static List&lt;ThemeDefinition&gt; LoadBuiltInThemes
- [ ] G2266 [L353](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L353) static List&lt;ThemeDefinition&gt; LoadCustomThemes
- [ ] G2267 [L375](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L375) public static bool TryPreviewFile
- [ ] G2268 [L414](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L414) static bool IsZipHeader
- [ ] G2269 [L418](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L418) public static bool TryParseZipPack
- [ ] G2270 [L538](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L538) public static bool TryInstallFile
- [ ] G2271 [L591](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L591) public static bool UninstallCustom
- [ ] G2272 [L616](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L616) public static bool TryParse
- [ ] G2273 [L838](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L838) public static ResourceDictionary Build
- [ ] G2274 [L844](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L844) public static ResourceDictionary Build
- [ ] G2275 [L967](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L967) void PropagateIfOmitted
- [ ] G2276 [L974](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L974) PropagateIfOmitted
- [ ] G2277 [L975](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L975) PropagateIfOmitted
- [ ] G2278 [L976](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L976) PropagateIfOmitted
- [ ] G2279 [L977](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L977) PropagateIfOmitted
- [ ] G2280 [L978](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L978) PropagateIfOmitted
- [ ] G2281 [L979](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L979) PropagateIfOmitted
- [ ] G2282 [L980](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L980) PropagateIfOmitted
- [ ] G2283 [L981](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L981) PropagateIfOmitted
- [ ] G2284 [L982](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L982) PropagateIfOmitted
- [ ] G2285 [L987](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L987) PropagateIfOmitted
- [ ] G2286 [L988](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L988) PropagateIfOmitted
- [ ] G2287 [L993](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L993) PropagateIfOmitted
- [ ] G2288 [L994](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L994) PropagateIfOmitted
- [ ] G2289 [L998](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L998) PropagateIfOmitted
- [ ] G2290 [L1000](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L1000) PropagateIfOmitted
- [ ] G2291 [L1004](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L1004) PropagateIfOmitted
- [ ] G2292 [L1008](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L1008) PropagateIfOmitted
- [ ] G2293 [L1010](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L1010) PropagateIfOmitted
- [ ] G2294 [L1016](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L1016) PropagateIfOmitted
- [ ] G2295 [L1017](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L1017) PropagateIfOmitted
- [ ] G2296 [L1018](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L1018) PropagateIfOmitted
- [ ] G2297 [L1019](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L1019) PropagateIfOmitted
- [ ] G2298 [L1020](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L1020) PropagateIfOmitted
- [ ] G2299 [L1021](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L1021) PropagateIfOmitted
- [ ] G2300 [L1022](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L1022) PropagateIfOmitted
- [ ] G2301 [L1023](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L1023) PropagateIfOmitted
- [ ] G2302 [L1024](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L1024) PropagateIfOmitted
- [ ] G2303 [L1025](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L1025) PropagateIfOmitted
- [ ] G2304 [L1026](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L1026) PropagateIfOmitted
- [ ] G2305 [L1027](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L1027) PropagateIfOmitted
- [ ] G2306 [L1028](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L1028) PropagateIfOmitted
- [ ] G2307 [L1031](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L1031) Color ResolveColorExpr
- [ ] G2308 [L1160](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L1160) public static Brush Swatch
- [ ] G2309 [L1201](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L1201) static
- [ ] G2310 [L1217](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L1217) static bool TryParseChrome
- [ ] G2311 [L1262](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L1262) static bool TryParseGeometry
- [ ] G2312 [L1284](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L1284) static bool TryParseArt
- [ ] G2313 [L1315](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L1315) static bool TryOptionalAssetRef
- [ ] G2314 [L1331](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L1331) static bool TryOptionalImageSpec
- [ ] G2315 [L1364](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L1364) static Stretch ParseStretch
- [ ] G2316 [L1372](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L1372) static bool TryReadLocalized
- [ ] G2317 [L1397](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L1397) static bool TryParseAccent
- [ ] G2318 [L1412](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L1412) static bool TryParseMetrics
- [ ] G2319 [L1429](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L1429) static bool TryParseTokenMap
- [ ] G2320 [L1453](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L1453) static bool ValidateSwatchSpec
- [ ] G2321 [L1487](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L1487) static bool ValidateComplexBrushSpec
- [ ] G2322 [L1542](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L1542) static bool TryBuildComplexBrush
- [ ] G2323 [L1632](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L1632) static ImageBrush? BuildImageBrush
- [ ] G2324 [L1651](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L1651) static bool TryDecodeImage
- [ ] G2325 [L1672](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L1672) static Point ReadPoint
- [ ] G2326 [L1679](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L1679) static bool TryOptionalColor
- [ ] G2327 [L1690](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L1690) static bool TryOptionalDouble
- [ ] G2328 [L1700](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L1700) static bool TryOptionalThickness
- [ ] G2329 [L1728](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L1728) static bool TryOptionalCornerRadius
- [ ] G2330 [L1755](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L1755) static bool TryGetDouble
- [ ] G2331 [L1764](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L1764) static bool IsValidColorOrRef
- [ ] G2332 [L1776](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L1776) internal static bool TryParseColorLiteral
- [ ] G2333 [L1820](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L1820) static Color C
- [ ] G2334 [L1821](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L1821) static SolidColorBrush B
- [ ] G2335 [L1822](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L1822) static Color A
- [ ] G2336 [L1824](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L1824) static FontFamily UiFont
- [ ] G2337 [L1850](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L1850) static Brush Dots
- [ ] G2338 [L1868](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L1868) static Brush Bands
- [ ] G2339 [L1882](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L1882) static Color Lighten
- [ ] G2340 [L1884](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/Theme.cs#L1884) static Color Darken

### 动效调用 · app/client/ThemeXamlSandbox.cs

- [ ] G2341 [L33](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ThemeXamlSandbox.cs#L33) &quot;BeginStoryboard&quot;, &quot;StopStoryboard&quot;, &quot;Storyboard&quot;,
- [ ] G2342 [L34](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ThemeXamlSandbox.cs#L34) &quot;DoubleAnimation&quot;, &quot;ColorAnimation&quot;, &quot;ThicknessAnimation&quot;, &quot;PointAnimation&quot;,

### 逻辑 · app/client/ThemeXamlSandbox.cs

- [ ] G2343 [L87](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ThemeXamlSandbox.cs#L87) public static bool TrySanitize
- [ ] G2344 [L151](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ThemeXamlSandbox.cs#L151) public static bool TryLoad
- [ ] G2345 [L183](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ThemeXamlSandbox.cs#L183) static bool ValidateElement
- [ ] G2346 [L333](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ThemeXamlSandbox.cs#L333) static bool ValidateAttributeValue
- [ ] G2347 [L364](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ThemeXamlSandbox.cs#L364) static bool ValidateTextContent
- [ ] G2348 [L375](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/ThemeXamlSandbox.cs#L375) internal static string? NormalizeAssetPath

### 逻辑 · app/client/TrayGlyph.cs

- [ ] G2349 [L23](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/TrayGlyph.cs#L23) public static bool Chosen
- [ ] G2350 [L31](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/TrayGlyph.cs#L31) public static bool TaskbarIsLight
- [ ] G2351 [L38](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/TrayGlyph.cs#L38) internal static Bitmap Draw
- [ ] G2352 [L77](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/TrayGlyph.cs#L77) public static Icon Create
- [ ] G2353 [L82](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/TrayGlyph.cs#L82) ? Draw
- [ ] G2354 [L93](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/TrayGlyph.cs#L93) static Bitmap DrawReceiveState
- [ ] G2355 [L130](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/TrayGlyph.cs#L130) static Stream OpenAsset
- [ ] G2356 [L138](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/TrayGlyph.cs#L138) public static int SelfTest
- [ ] G2357 [L144](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/TrayGlyph.cs#L144) int At
- [ ] G2358 [L176](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/TrayGlyph.cs#L176) void Check

### 事件 · app/client/TrayMenu.xaml

- [ ] G2359 [L29](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/TrayMenu.xaml#L29) Button OpenItem · Click → Open_Click
- [ ] G2360 [L40](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/TrayMenu.xaml#L40) Button AllowItem · Click → Allow_Click
- [ ] G2361 [L43](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/TrayMenu.xaml#L43) Button AutoAcceptItem · Click → AutoAccept_Click
- [ ] G2362 [L46](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/TrayMenu.xaml#L46) Button ModeItem · Click → Mode_Click
- [ ] G2363 [L53](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/TrayMenu.xaml#L53) Button · Click → Wifi_Click
- [ ] G2364 [L59](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/TrayMenu.xaml#L59) Button · Click → Settings_Click
- [ ] G2365 [L62](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/TrayMenu.xaml#L62) Button · Click → Report_Click
- [ ] G2366 [L66](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/TrayMenu.xaml#L66) Button · Click → Quit_Click

### 控件 · app/client/TrayMenu.xaml

- [ ] G2367 [L1](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/TrayMenu.xaml#L1) Window · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2368 [L10](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/TrayMenu.xaml#L10) Grid ModeHost · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2369 [L14](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/TrayMenu.xaml#L14) Border ModePanel · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2370 [L15](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/TrayMenu.xaml#L15) DropShadowEffect ModeShadow · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2371 [L16](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/TrayMenu.xaml#L16) StackPanel ModeList · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2372 [L25](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/TrayMenu.xaml#L25) DropShadowEffect MenuShadow · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2373 [L29](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/TrayMenu.xaml#L29) Button OpenItem · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2374 [L32](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/TrayMenu.xaml#L32) local:AirDropMark OpenAirMark · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2375 [L33](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/TrayMenu.xaml#L33) local:CatMark OpenCatMark · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2376 [L34](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/TrayMenu.xaml#L34) Image OpenBrandArt · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2377 [L40](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/TrayMenu.xaml#L40) Button AllowItem · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2378 [L43](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/TrayMenu.xaml#L43) Button AutoAcceptItem · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2379 [L46](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/TrayMenu.xaml#L46) Button ModeItem · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2380 [L53](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/TrayMenu.xaml#L53) Button · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2381 [L56](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/TrayMenu.xaml#L56) Border PluginMenuRule · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2382 [L57](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/TrayMenu.xaml#L57) StackPanel PluginMenuHost · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2383 [L59](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/TrayMenu.xaml#L59) Button · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2384 [L62](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/TrayMenu.xaml#L62) Button · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2385 [L66](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/TrayMenu.xaml#L66) Button · 布局、所有可达状态、鼠标与键盘操作

### 动态绑定 · app/client/TrayMenu.xaml.cs

- [ ] G2386 [L38](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/TrayMenu.xaml.cs#L38) _trayWatch.Tick += (_, _) =&gt; { if (!IsWindowVisible(_trayFlyout)) Shut(); };
- [ ] G2387 [L138](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/TrayMenu.xaml.cs#L138) b.Click += (_, _) =&gt; { A.SendPluginUiAction(plugin, &quot;tray&quot;, actionId); Shut(); };
- [ ] G2388 [L186](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/TrayMenu.xaml.cs#L186) b.Click += (_, _) =&gt; { A.QuickModes.Select(key); Shut(); };

### 逻辑 · app/client/TrayMenu.xaml.cs

- [ ] G2389 [L24](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/TrayMenu.xaml.cs#L24) public TrayMenu
- [ ] G2390 [L42](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/TrayMenu.xaml.cs#L42) public void ShowAt
- [ ] G2391 [L63](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/TrayMenu.xaml.cs#L63) internal void Shut
- [ ] G2392 [L93](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/TrayMenu.xaml.cs#L93) public void RefreshThemeVisuals
- [ ] G2393 [L107](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/TrayMenu.xaml.cs#L107) void BuildPluginMenus
- [ ] G2394 [L145](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/TrayMenu.xaml.cs#L145) internal void OpenModes
- [ ] G2395 [L147](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/TrayMenu.xaml.cs#L147) void Mode_Click
- [ ] G2396 [L159](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/TrayMenu.xaml.cs#L159) void BuildModes
- [ ] G2397 [L191](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/TrayMenu.xaml.cs#L191) void Open_Click
- [ ] G2398 [L192](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/TrayMenu.xaml.cs#L192) void Allow_Click
- [ ] G2399 [L193](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/TrayMenu.xaml.cs#L193) void AutoAccept_Click
- [ ] G2400 [L194](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/TrayMenu.xaml.cs#L194) void Wifi_Click
- [ ] G2401 [L195](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/TrayMenu.xaml.cs#L195) void Settings_Click
- [ ] G2402 [L196](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/TrayMenu.xaml.cs#L196) void Report_Click
- [ ] G2403 [L197](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/TrayMenu.xaml.cs#L197) void Quit_Click

### 事件 · app/client/WarningWindow.xaml

- [ ] G2404 [L1](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WarningWindow.xaml#L1) Window · KeyDown → Window_KeyDown
- [ ] G2405 [L46](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WarningWindow.xaml#L46) StackPanel · MouseLeftButtonDown → HeaderDrag
- [ ] G2406 [L56](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WarningWindow.xaml#L56) Button {local:T send.close} · Click → Close_Click
- [ ] G2407 [L94](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WarningWindow.xaml#L94) Button ConfirmButton · Click → Close_Click

### 控件 · app/client/WarningWindow.xaml

- [ ] G2408 [L1](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WarningWindow.xaml#L1) Window · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2409 [L16](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WarningWindow.xaml#L16) Border Card · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2410 [L20](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WarningWindow.xaml#L20) DropShadowEffect CardShadow · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2411 [L24](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WarningWindow.xaml#L24) RowDefinition TopAccentRow · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2412 [L30](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WarningWindow.xaml#L30) Border TopAccentBar · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2413 [L47](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WarningWindow.xaml#L47) Border PillBadge · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2414 [L50](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WarningWindow.xaml#L50) TextBlock PillText · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2415 [L53](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WarningWindow.xaml#L53) TextBlock TitleText · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2416 [L56](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WarningWindow.xaml#L56) Button {local:T send.close} · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2417 [L69](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WarningWindow.xaml#L69) Border WarnIconBox · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2418 [L74](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WarningWindow.xaml#L74) Path FolderFillPath · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2419 [L76](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WarningWindow.xaml#L76) Line FolderCrease · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2420 [L77](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WarningWindow.xaml#L77) Ellipse BadgeDisc · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2421 [L78](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WarningWindow.xaml#L78) Line BadgeStem · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2422 [L79](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WarningWindow.xaml#L79) Ellipse BadgeDot · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2423 [L84](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WarningWindow.xaml#L84) TextBlock LeadText · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2424 [L85](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WarningWindow.xaml#L85) TextBlock BodyText · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2425 [L94](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WarningWindow.xaml#L94) Button ConfirmButton · 布局、所有可达状态、鼠标与键盘操作

### 逻辑 · app/client/WarningWindow.xaml.cs

- [ ] G2426 [L14](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WarningWindow.xaml.cs#L14) public WarningWindow
- [ ] G2427 [L31](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WarningWindow.xaml.cs#L31) public void RefreshThemeVisuals
- [ ] G2428 [L48](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WarningWindow.xaml.cs#L48) internal static void Show
- [ ] G2429 [L51](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WarningWindow.xaml.cs#L51) internal static void Show
- [ ] G2430 [L63](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WarningWindow.xaml.cs#L63) void ClampToOwnerScreen
- [ ] G2431 [L76](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WarningWindow.xaml.cs#L76) void HeaderDrag
- [ ] G2432 [L83](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WarningWindow.xaml.cs#L83) void Close_Click
- [ ] G2433 [L85](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WarningWindow.xaml.cs#L85) void Window_KeyDown

### 事件 · app/client/WifiWindow.xaml

- [ ] G2434 [L29](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml#L29) Button Close · Click → Close_Click
- [ ] G2435 [L51](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml#L51) Button SwitchModeButton · Click → SwitchMode_Click
- [ ] G2436 [L54](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml#L54) ScrollViewer Concurrent · VerticalScrollBarVisibility → Auto
- [ ] G2437 [L66](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml#L66) Button DisconnectButton · Click → Disconnect_Click
- [ ] G2438 [L84](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml#L84) Button {local:T wifi.openLogin} · Click → Portal_Click
- [ ] G2439 [L95](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml#L95) Button ResumeButton · Click → SwitchMode_Click
- [ ] G2440 [L101](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml#L101) Button {local:T wifi.hiddenShort} · Click → ShowHidden_Click
- [ ] G2441 [L102](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml#L102) Button RefreshButton · Click → Refresh_Click
- [ ] G2442 [L123](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml#L123) Button {local:T wifi.connect} · Click → Hidden_Click
- [ ] G2443 [L132](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml#L132) Button {local:T wifi.rescan} · Click → Refresh_Click

### 控件 · app/client/WifiWindow.xaml

- [ ] G2444 [L1](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml#L1) Window · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2445 [L29](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml#L29) Button Close · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2446 [L43](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml#L43) StackPanel NotConcurrent · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2447 [L49](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml#L49) TextBlock NotConcurrentHint · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2448 [L51](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml#L51) Button SwitchModeButton · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2449 [L54](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml#L54) ScrollViewer Concurrent · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2450 [L62](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml#L62) Border CurrentCard · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2451 [L66](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml#L66) Button DisconnectButton · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2452 [L68](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml#L68) TextBlock StateGlyph · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2453 [L71](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml#L71) TextBlock StateTitle · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2454 [L72](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml#L72) TextBlock StateDetail · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2455 [L75](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml#L75) StackPanel AddressRow · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2456 [L78](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml#L78) TextBlock GatewayText · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2457 [L79](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml#L79) TextBlock IpText · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2458 [L81](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml#L81) StackPanel PortalRow · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2459 [L82](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml#L82) TextBlock PortalHint · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2460 [L84](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml#L84) Button {local:T wifi.openLogin} · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2461 [L85](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml#L85) StackPanel PortalFallback · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2462 [L87](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml#L87) TextBox PortalUrlText · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2463 [L95](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml#L95) Button ResumeButton · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2464 [L97](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml#L97) StackPanel NetworkSettings · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2465 [L101](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml#L101) Button {local:T wifi.hiddenShort} · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2466 [L102](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml#L102) Button RefreshButton · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2467 [L114](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml#L114) TextBlock ScanText · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2468 [L116](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml#L116) TextBlock ErrorText · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2469 [L119](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml#L119) Border HiddenForm · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2470 [L121](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml#L121) TextBox HiddenSsid · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2471 [L123](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml#L123) Button {local:T wifi.connect} · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2472 [L124](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml#L124) PasswordBox HiddenPassword · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2473 [L129](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml#L129) Border EmptyCard · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2474 [L132](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml#L132) Button {local:T wifi.rescan} · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2475 [L135](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml#L135) Border NetworkCard · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2476 [L136](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml#L136) StackPanel NetworkList · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2477 [L143](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml#L143) TextBlock SavedTitle · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2478 [L146](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml#L146) StackPanel SavedList · 布局、所有可达状态、鼠标与键盘操作

### 动态绑定 · app/client/WifiWindow.xaml.cs

- [ ] G2479 [L40](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml.cs#L40) NetworkChange.NetworkAddressChanged += OnAddressChanged;
- [ ] G2480 [L43](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml.cs#L43) Connectivity.NetworkStatusChanged += OnNetworkStatusChanged;
- [ ] G2481 [L47](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml.cs#L47) A.Service.Connected += OnServiceConnection;
- [ ] G2482 [L48](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml.cs#L48) A.Service.State += OnState;
- [ ] G2483 [L49](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml.cs#L49) A.Service.Reply += OnReply;
- [ ] G2484 [L370](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml.cs#L370) go.Click += (_, _) =&gt; { _expanded = null; Connect(ssid, pass.Password, auto.IsChecked == true); };
- [ ] G2485 [L371](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml.cs#L371) pass.KeyDown += (_, e) =&gt; { if (e.Key == System.Windows.Input.Key.Enter) { _expanded = null; Connect(ssid, pass.Password, auto.IsChecke
- [ ] G2486 [L385](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml.cs#L385) action.Click += (_, _) =&gt;
- [ ] G2487 [L405](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml.cs#L405) forget.Click += (_, _) =&gt; A.Service.Send(new JsonObject { [&quot;do&quot;] = &quot;wifi-forget&quot;, [&quot;ssid&quot;] = ssid });
- [ ] G2488 [L419](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml.cs#L419) connect.Click += (_, _) =&gt; Connect(ssid, null, null, hidden: true);
- [ ] G2489 [L432](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml.cs#L432) check.Click += (_, _) =&gt; A.Service.Send(new JsonObject { [&quot;do&quot;] = &quot;wifi-auto&quot;, [&quot;ssid&quot;] = ssid, [&quot;on&quot;] = check.IsChecked == true });

### 逻辑 · app/client/WifiWindow.xaml.cs

- [ ] G2490 [L36](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml.cs#L36) public WifiWindow
- [ ] G2491 [L63](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml.cs#L63) void OnState
- [ ] G2492 [L65](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml.cs#L65) void OnServiceConnection
- [ ] G2493 [L70](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml.cs#L70) void OnAddressChanged
- [ ] G2494 [L71](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml.cs#L71) void OnNetworkStatusChanged
- [ ] G2495 [L73](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml.cs#L73) async void RefreshAddress
- [ ] G2496 [L96](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml.cs#L96) void SetConnectedSsid
- [ ] G2497 [L111](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml.cs#L111) void RefreshAddressText
- [ ] G2498 [L119](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml.cs#L119) void OnReply
- [ ] G2499 [L132](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml.cs#L132) void ShowError
- [ ] G2500 [L138](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml.cs#L138) void Scan
- [ ] G2501 [L140](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml.cs#L140) void Connect
- [ ] G2502 [L149](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml.cs#L149) static string Bars
- [ ] G2503 [L151](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml.cs#L151) static string SecurityText
- [ ] G2504 [L163](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml.cs#L163) static
- [ ] G2505 [L179](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml.cs#L179) internal void RefreshThemeVisuals
- [ ] G2506 [L187](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml.cs#L187) internal static bool CardCannotKeepWifi
- [ ] G2507 [L191](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml.cs#L191) internal void Render
- [ ] G2508 [L294](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml.cs#L294) Border RowBox
- [ ] G2509 [L306](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml.cs#L306) UIElement Row
- [ ] G2510 [L446](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml.cs#L446) void Refresh_Click
- [ ] G2511 [L448](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml.cs#L448) void Disconnect_Click
- [ ] G2512 [L450](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml.cs#L450) void ShowHidden_Click
- [ ] G2513 [L453](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml.cs#L453) void Hidden_Click
- [ ] G2514 [L461](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml.cs#L461) void SwitchMode_Click
- [ ] G2515 [L463](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml.cs#L463) void Portal_Click
- [ ] G2516 [L480](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/WifiWindow.xaml.cs#L480) void Close_Click

### 逻辑 · app/client/XiaomiLyraDiagnostics.cs

- [ ] G2517 [L6](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/XiaomiLyraDiagnostics.cs#L6) internal static int LoginWindow

### 事件 · app/client/XiaomiLyraLoginWindow.xaml

- [ ] G2518 [L1](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/XiaomiLyraLoginWindow.xaml#L1) Window · KeyDown → Window_KeyDown
- [ ] G2519 [L41](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/XiaomiLyraLoginWindow.xaml#L41) Border · MouseLeftButtonDown → HeaderDrag
- [ ] G2520 [L44](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/XiaomiLyraLoginWindow.xaml#L44) Button {local:T send.close} · Click → Close_Click
- [ ] G2521 [L102](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/XiaomiLyraLoginWindow.xaml#L102) Button RetryButton · Click → Retry_Click
- [ ] G2522 [L106](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/XiaomiLyraLoginWindow.xaml#L106) Button {local:T dialog.cancel} · Click → Close_Click

### 控件 · app/client/XiaomiLyraLoginWindow.xaml

- [ ] G2523 [L1](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/XiaomiLyraLoginWindow.xaml#L1) Window · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2524 [L44](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/XiaomiLyraLoginWindow.xaml#L44) Button {local:T send.close} · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2525 [L72](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/XiaomiLyraLoginWindow.xaml#L72) Image QrImage · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2526 [L75](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/XiaomiLyraLoginWindow.xaml#L75) TextBlock QrPlaceholder · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2527 [L89](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/XiaomiLyraLoginWindow.xaml#L89) TextBlock StatusText · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2528 [L98](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/XiaomiLyraLoginWindow.xaml#L98) TextBlock SecurityText · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2529 [L102](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/XiaomiLyraLoginWindow.xaml#L102) Button RetryButton · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2530 [L106](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/XiaomiLyraLoginWindow.xaml#L106) Button {local:T dialog.cancel} · 布局、所有可达状态、鼠标与键盘操作

### 逻辑 · app/client/XiaomiLyraLoginWindow.xaml.cs

- [ ] G2531 [L15](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/XiaomiLyraLoginWindow.xaml.cs#L15) public XiaomiLyraLoginWindow
- [ ] G2532 [L24](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/XiaomiLyraLoginWindow.xaml.cs#L24) async Task StartLoginAsync
- [ ] G2533 [L59](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/XiaomiLyraLoginWindow.xaml.cs#L59) static BitmapImage LoadImage
- [ ] G2534 [L73](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/XiaomiLyraLoginWindow.xaml.cs#L73) async void Retry_Click
- [ ] G2535 [L75](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/XiaomiLyraLoginWindow.xaml.cs#L75) void HeaderDrag
- [ ] G2536 [L82](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/XiaomiLyraLoginWindow.xaml.cs#L82) void Close_Click
- [ ] G2537 [L84](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/XiaomiLyraLoginWindow.xaml.cs#L84) void Window_KeyDown

### 事件 · app/client/XiaomiShareWindow.xaml

- [ ] G2538 [L1](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/XiaomiShareWindow.xaml#L1) Window · KeyDown → Window_KeyDown
- [ ] G2539 [L47](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/XiaomiShareWindow.xaml#L47) StackPanel · MouseLeftButtonDown → HeaderDrag
- [ ] G2540 [L57](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/XiaomiShareWindow.xaml#L57) Button {local:T send.close} · Click → Close_Click
- [ ] G2541 [L86](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/XiaomiShareWindow.xaml#L86) TextBox SsidBox · TextChanged → Pairing_Changed
- [ ] G2542 [L90](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/XiaomiShareWindow.xaml#L90) TextBox NetworkKeyBox · TextChanged → NetworkKey_Changed
- [ ] G2543 [L111](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/XiaomiShareWindow.xaml#L111) Button {local:T mx.refresh} · Click → Refresh_Click
- [ ] G2544 [L113](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/XiaomiShareWindow.xaml#L113) Button {local:T dialog.confirm} · Click → Close_Click

### 控件 · app/client/XiaomiShareWindow.xaml

- [ ] G2545 [L1](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/XiaomiShareWindow.xaml#L1) Window · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2546 [L17](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/XiaomiShareWindow.xaml#L17) Border Card · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2547 [L21](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/XiaomiShareWindow.xaml#L21) DropShadowEffect CardShadow · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2548 [L57](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/XiaomiShareWindow.xaml#L57) Button {local:T send.close} · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2549 [L74](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/XiaomiShareWindow.xaml#L74) Image QrImage · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2550 [L86](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/XiaomiShareWindow.xaml#L86) TextBox SsidBox · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2551 [L90](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/XiaomiShareWindow.xaml#L90) TextBox NetworkKeyBox · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2552 [L98](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/XiaomiShareWindow.xaml#L98) TextBlock EndpointText · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2553 [L108](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/XiaomiShareWindow.xaml#L108) TextBlock StatusText · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2554 [L111](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/XiaomiShareWindow.xaml#L111) Button {local:T mx.refresh} · 布局、所有可达状态、鼠标与键盘操作
- [ ] G2555 [L113](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/XiaomiShareWindow.xaml#L113) Button {local:T dialog.confirm} · 布局、所有可达状态、鼠标与键盘操作

### 逻辑 · app/client/XiaomiShareWindow.xaml.cs

- [ ] G2556 [L16](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/XiaomiShareWindow.xaml.cs#L16) public XiaomiShareWindow
- [ ] G2557 [L30](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/XiaomiShareWindow.xaml.cs#L30) void RenderQr
- [ ] G2558 [L66](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/XiaomiShareWindow.xaml.cs#L66) void Pairing_Changed
- [ ] G2559 [L68](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/XiaomiShareWindow.xaml.cs#L68) void NetworkKey_Changed
- [ ] G2560 [L70](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/XiaomiShareWindow.xaml.cs#L70) void Refresh_Click
- [ ] G2561 [L72](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/XiaomiShareWindow.xaml.cs#L72) void HeaderDrag
- [ ] G2562 [L79](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/XiaomiShareWindow.xaml.cs#L79) void Close_Click
- [ ] G2563 [L81](https://github.com/zheznanohana/nekodrop/blob/fbe4051fd0b84e0da7614ebb378890bab67861fc/app/client/XiaomiShareWindow.xaml.cs#L81) void Window_KeyDown
