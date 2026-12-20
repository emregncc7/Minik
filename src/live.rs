// Integration checks run only when explicitly requested on the target PC.
use super::*;
#[repr(C)]
struct Point(i32,i32);
#[link(name="user32")]
extern "system" {
    fn IsWindowVisible(hwnd:H)->i32;
    fn GetDpiForWindow(hwnd:H)->u32;
    fn WindowFromPoint(p:Point)->H;
}
#[test]
#[ignore]
fn taskbar_window() {
    unsafe {
        SetProcessDpiAwarenessContext(-4);
        let widget=FindWindowA(CLASS.as_ptr(),null());
        let tray=FindWindowA(b"Shell_TrayWnd\0".as_ptr(),null());
        assert_ne!(tray,0);
        assert_ne!(widget,0);
        assert_ne!(IsWindowVisible(widget),0);
        let wr=placement::bounds(widget);
        let bar=placement::bounds(tray);
        let dpi=GetDpiForWindow(tray);
        println!("tray={bar:?} widget={wr:?} dpi={dpi}");
        assert_eq!(wr[0]-bar[0],paint::px(16,dpi));
        assert_eq!(wr[2]-wr[0],paint::px(WIDTH,dpi));
        assert_eq!(wr[3]-wr[1],paint::px(36,dpi));
        assert!(wr[1]>=bar[1] && wr[3]<=bar[3]);
        let behind=WindowFromPoint(Point((wr[0]+wr[2])/2,(wr[1]+wr[3])/2));
        assert_ne!(behind,0);
        assert_ne!(behind,widget);
    }
}
#[test]
#[ignore]
fn cpu_ram() {
    unsafe {
        let _=metrics::sample();
        std::thread::sleep(std::time::Duration::from_secs(2));
        let (cpu,ram)=metrics::sample();
        println!("CPU={cpu:?} RAM={ram:?}");
        assert!(cpu.unwrap()<=100 && ram.unwrap()<=100);
    }
}
