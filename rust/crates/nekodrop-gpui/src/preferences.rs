// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use serde_json::json;
const KEYS: [&str; 13] = [
    "Discoverable",
    "LocalSendOn",
    "QuickShareOn",
    "HuaweiShareOn",
    "XiaomiShareOn",
    "MtaOn",
    "ShowTransferSpeed",
    "CheckUpdates",
    "PreviewUpdates",
    "DeleteInstallerAfterInstall",
    "AppleIdOn",
    "PreserveTimestamps",
    "AutoCopyReceivedText",
];
fn copy(x: f32, y: f32, w: f32, t: &'static str) -> Div {
    at(x, y, w, 68.)
        .text_size(px(12.))
        .line_height(px(16.))
        .text_color(rgb(SUB))
        .child(t)
}
impl Ui {
    pub fn save(&self) {
        let mut patch = json!({});
        let name = self.edit.text.trim();
        if !name.is_empty() && name != self.name && name.chars().count() <= 64 {
            patch["DeviceName"] = json!(name);
            patch["DeviceNameFromPc"] = json!(false)
        }
        if self.sort != self.state.sort {
            patch["SortReceivedFiles"] = json!(self.sort)
        }
        if self.folder != self.state.folder && !self.folder.is_empty() {
            patch["SaveFolder"] = json!(self.folder)
        }
        for (i, (old, new)) in self.state.options.iter().zip(&self.options).enumerate() {
            if old != new {
                patch[KEYS[i]] = json!(new)
            }
        }
        if patch != json!({}) {
            self.dispatch(live::Action::Settings(patch))
        }
    }
    fn switch(&self, index: usize, y: f32, cx: &mut Context<Self>) -> Stateful<Div> {
        let on = self.options.get(index).copied().unwrap_or(false);
        click(
            pages::toggle(483., y, on),
            800 + index,
            cx,
            move |s, _, _| {
                if let Some(v) = s.options.get_mut(index) {
                    *v = !*v
                }
            },
        )
    }
    pub fn section(&self, cx: &mut Context<Self>) -> Div {
        let mut list = div().relative().w_full().h(px(584.));
        let card = |y, h, title| {
            panel(16., y, 520., h, 8., CARD).child(strong(txt(14., 23., 464., title, 13., INK)))
        };
        match self.tab{
 1=>{
 list=list.child(card(16.,127.,"网络与 AirDrop 模式")).child(panel(31.,59.,490.,72.,8.,TINT).border_color(rgb(TEAL)))
 .child(strong(txt(54.,80.,390.,"启用 AirDrop",13.,INK))).child(copy(54.,96.,410.,"保持附近设备可见。关闭后，其他局域网互传协议仍可使用。")).child(self.switch(0,76.,cx));
 for(i,(key,name,desc))in [(6,"显示传输速度","发送和接收时显示实时传输速度。"),(11,"保留原始时间","保留发送方提供的文件时间。"),(12,"自动复制收到的文本","收到文本或链接后，复制到剪贴板。")].into_iter().enumerate(){
 let y=154.+i as f32*90.;list=list.child(card(y,80.,name)).child(copy(31.,y+38.,423.,desc)).child(self.switch(key,y+29.,cx))
 }
 }
 2=>{list=list.child(card(16.,82.,"Apple ID 与仅限联系人　 实验性")).child(copy(31.,52.,430.,"打开后可以登录 Apple ID 或导入 Mac 的证书，让这台电脑像 Mac 一样支持「仅限联系人」。关闭时身份保留但不使用。")).child(self.switch(10,47.,cx))
 .child(card(108.,195.,"谁可以给我发送")).child(panel(31.,150.,490.,57.,8.,CARD)).child(strong(txt(66.,170.,330.,"所有人",13.,INK))).child(copy(66.,182.,430.,"附近所有设成「所有人（10 分钟）」的 iPhone 和 Mac 都能看到这台电脑"))
 .child(panel(31.,215.,490.,73.,8.,CARD)).child(strong(txt(66.,235.,320.,"仅限联系人",13.,INK))).child(copy(66.,248.,430.,"只接收你自己的设备和通讯录里的人；需要先登录 Apple ID 或导入 Mac 的证书"))
 .child(card(313.,151.,"AirDrop 身份")).child(txt(31.,358.,470.,"登录和证书管理暂未接入 GPUI",12.,SUB))
 }
 3=>{
 list=list.h(px(960.));
 for(key,y,h,title,desc) in [
 (5,16.,82.,"启用 OPPO 互传（同局域网）　 实验性","纯用户态蓝牙发现 + 局域网直传，无需额外驱动。支持 OPPO / 一加 / 真我手机双向互传；请保持手机与电脑处于同一 Wi-Fi 局域网。"),
 (1,384.,81.,"启用 LocalSend 互传（同局域网）　 实验性","和装了 LocalSend 的手机、电脑互传（安卓、iPhone、Mac、Windows、Linux 都行），需要在同一个 Wi-Fi 或局域网里。使用 TCP / UDP 53317 端口。"),
 (2,475.,97.,"启用 Quick Share 互传（同局域网）　 实验性","与 Android 系统 Quick Share 在同一局域网收发文件，无需手机另装应用。接收前请在两台设备核对验证码。请使用「所有人」可见。"),
 (3,582.,97.,"启用华为分享（同局域网）　 实验性","与华为、鸿蒙手机和平板的「华为分享」在同一局域网收发文件，无需手机另装应用。首次传输请在手机的华为分享中选择「所有人可见」。使用 UDP 5684。"),
 (4,690.,129.,"启用小米澎湃 OS 互传　 实验性","电脑 ↔ 手机：首次用小米账号扫码登录后，同一局域网内可直接发现并双向收发。手机 → 电脑请在文件管理中长按文件 → 发送 → 我的笔记本。") ]{
 list=list.child(card(y,h,title)).child(copy(31.,y+36.,432.,desc)).child(self.switch(key,y+h/2.-10.,cx))
 }
 list=list.child(card(108.,123.,"找不到手机？导出蓝牙诊断")).child(copy(31.,144.,480.,"OPPO / 一加 / 真我手机没有出现时，请确认已打开蓝牙和互传，并保持屏幕点亮。"))
 .child(card(241.,133.,"使用说明与兼容范围")).child(copy(31.,281.,484.,"· 接收：打开本开关并保持电脑蓝牙开启后，OPPO 系手机系统分享页即可直接看到这台电脑。\n· 发送：打开手机的互传，在 nekodrop 雷达或列表中点击手机即可发送。"))
 .child(card(830.,110.,"中继：按规则转发")).child(copy(31.,865.,450.,"现有转发规则由传输引擎执行。"))
 }
 4|5=>{
 let title=if self.tab==4{"本机的模块"}else{"模块商店"};
 list=list.h(px(740.)).child(card(16.,82.,title)).child(copy(31.,52.,485.,"AirDrop 是核心，始终安装。其他部分可以随时加装或卸掉，改动需要管理员权限。"))
 .child(panel(16.,108.,246.,30.,8.,CARD)).child(txt(27.,123.,235.,"全部　 界面　 协议　 账号　 联动　 工具",12.,TEAL));
 for(i,(name,desc))in [("主题管理器","强调色、内置主题和导入自定义主题。"),("拖拽悬浮窗","拖动文件时在屏幕边缘出现，直接拖上去发送。"),("访达风格窗口","完全模仿 macOS 访达的 AirDrop 窗口，可以替代面板。"),("雷达视图","附近设备环绕在本机周围。"),("列表视图","一行一个设备，更紧凑。"),("网格视图","大图标排列。装了两种以上视图可以切换。")].into_iter().enumerate(){
 let y=148.+i as f32*75.;list=list.child(card(y,65.,name)).child(copy(31.,y+36.,430.,desc))
 }
 }
 6=>{
 list=list.child(card(16.,234.,"无线网卡")).child(txt(31.,67.,484.,"没有自动识别出支持的网卡。可以在下面手动选择网卡和型号。",13.,SUB)).child(copy(31.,87.,482.,"只在自动识别失败时使用。选错型号可能无法启动 AirDrop。")).child(panel(31.,109.,490.,28.,6.,BG)).child(panel(31.,145.,490.,28.,6.,BG))
 .child(card(260.,130.,"实验性功能")).child(copy(31.,300.,470.,"网卡高级设置需要 Windows 服务。"))
 }
 7=>{
 let release=self.state.update_tag.clone();
 list=list.child(card(16.,344.,"nekodrop 3.2.5-alpha")).child(txt(31.,61.,393.,if self.state.update_status.is_empty(){"Windows 10 / 11 x64".to_owned()}else{self.state.update_status.clone()},12.,SUB))
 .child(click(button(435.,35.,94.,30.,if release.is_some(){"下载并安装"}else{"立即检查更新"},release.is_some()),930,cx,move|ui,_,_|ui.dispatch(live::Action::Update(release.clone()))))
 .child(at(31.,80.,490.,1.).bg(rgb(EDGE))).child(txt(31.,102.,420.,"自动检查更新",13.,INK)).child(self.switch(7,92.,cx))
 .child(txt(31.,134.,420.,"包括预览版",13.,INK)).child(self.switch(8,133.,cx)).child(copy(31.,145.,430.,"只提示，不会自行安装。安装前会核对 GitHub 公布的 SHA-256。"))
 .child(txt(31.,181.,420.,"更新下载源",13.,INK)).child(copy(31.,194.,410.,"自动先试 GitHub，失败再依次试镜像源。")).child(at(31.,236.,490.,1.).bg(rgb(EDGE)))
 .child(txt(31.,257.,430.,"安装完成后自动删除安装包",13.,INK)).child(self.switch(9,255.,cx)).child(copy(31.,270.,435.,"只在安装成功时删除，安装失败或中途取消时保留。"))
 }
 _=>{}
 }
        list
    }
}
