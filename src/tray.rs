use crate::{H, pets, palette};
use core::mem::{size_of, zeroed};

pub const CALLBACK:u32=0x8002;
const ID:u32=1;
const TOGGLE:u32=101;
const EXIT:u32=102;

#[repr(C)]
struct IconData {
    size:u32, owner:H, id:u32, flags:u32, message:u32, icon:H, tip:[u16;128],
    state:u32, mask:u32, info:[u16;256], version:u32, title:[u16;64],
    options:u32,guid:[u32;4],balloon:H,
}
const _:()=assert!(size_of::<IconData>()==976);

#[link(name="shell32")]
extern "system" {
    fn Shell_NotifyIconW(action:u32,data:*const IconData)->i32;
}
#[link(name="user32")]
extern "system" {
    fn CreateIcon(instance:H,w:i32,h:i32,planes:u8,bits:u8,and:*const u8,xor:*const u8)->H;
    fn DestroyIcon(icon:H)->i32;
    fn CreatePopupMenu()->H;
    fn AppendMenuW(menu:H,flags:u32,id:usize,label:*const u16)->i32;
    fn DestroyMenu(menu:H)->i32;
    fn SetForegroundWindow(hwnd:H)->i32;
    fn TrackPopupMenu(menu:H,flags:u32,x:i32,y:i32,reserved:i32,owner:H,rect:H)->u32;
    fn RegisterWindowMessageA(s:*const u8)->u32;
    fn ShowWindow(hwnd:H,mode:i32)->i32;
    fn GetCursorPos(pt:*mut [i32;2])->i32;
}

// 16x16 pixel art with a pale rim for the dark notification area.
fn bitmap()->([u8;32],[u32;256]){
    let mut and=[255u8;32];
    let mut argb=[0u32;256];
    for y in 0..16usize {
        for x in 0..16usize {
            let pixel=|dx:isize,dy:isize|->u8 {
                let (u,v)=(x as isize+dx-2,y as isize+dy-3);
                if !(0..11).contains(&u) || !(0..11).contains(&v){return b'.'}
                pets::PETS[0][v as usize][u as usize]
            };
            let c=match pixel(0,0) {
                b'#'=>0x30293E, b'+'=>palette::PETS[0], b'*'=>0xF7849F,
                _ if [(-1,0),(1,0),(0,-1),(0,1)].iter().any(|&(dx,dy)|pixel(dx,dy)!=b'.')=>0xFFF9FC,
                _=>continue,
            };
            and[y*2+x/8]&=!(0x80>>(x%8));
            argb[y*16+x]=0xFF000000|c;
        }
    }
    (and,argb)
}

static mut ICON:H=0;
static mut RESTART:u32=0;
static mut REGISTERED:bool=false;
static mut BUSY:bool=false;
static mut HIDDEN:bool=false;

unsafe fn data(hwnd:H)->IconData {
    let mut d:IconData=zeroed();
    d.size=size_of::<IconData>() as u32;
    d.owner=hwnd;
    d.id=ID;
    d
}

pub unsafe fn start(hwnd:H,instance:H) {
    RESTART=RegisterWindowMessageA(b"TaskbarCreated\0".as_ptr());
    let (mask,pixels)=bitmap();
    ICON=CreateIcon(instance,16,16,1,32,mask.as_ptr(),pixels.as_ptr().cast());
    ensure(hwnd);
}
pub unsafe fn ensure(hwnd:H) {
    if REGISTERED || ICON==0 || BUSY {return}
    BUSY=true;
    let mut d=data(hwnd);
    d.flags=1|2|4|0x80; // NIF_MESSAGE, ICON, TIP, SHOWTIP
    d.message=CALLBACK;
    d.icon=ICON;
    for (slot,c) in d.tip.iter_mut().zip("Minik • Sol tık: göster/gizle • Sağ tık: menü".encode_utf16()){
        *slot=c;
    }
    if Shell_NotifyIconW(0,&d)!=0 {
        REGISTERED=true;
        d.version=4;
        Shell_NotifyIconW(4,&d);
    }
    BUSY=false;
}
pub unsafe fn restarted(hwnd:H,msg:u32)->bool {
    if RESTART==0 || msg!=RESTART {return false}
    REGISTERED=false;
    ensure(hwnd);
    // A sleeping widget has no timer to retry a lost icon after Explorer restarts.
    if !REGISTERED && HIDDEN {show(hwnd);}
    true
}
pub unsafe fn stop(hwnd:H) {
    let d=data(hwnd);
    let old=ICON;
    ICON=0;
    if REGISTERED {Shell_NotifyIconW(2,&d);}
    REGISTERED=false;
    if old!=0 {DestroyIcon(old);}
}

pub unsafe fn hidden()->bool {HIDDEN}
pub unsafe fn show(hwnd:H) {
    HIDDEN=false;
    crate::tick(hwnd);
}
unsafe fn toggle(hwnd:H) {
    if HIDDEN {show(hwnd)} else {
        HIDDEN=true;
        crate::schedule::pause(hwnd);
        ShowWindow(hwnd,0);
    }
}

unsafe fn item(menu:H,id:u32,text:&str) {
    let mut label=[0u16;40];
    for (dst,c) in label.iter_mut().zip(text.encode_utf16()) {*dst=c;}
    AppendMenuW(menu,0,id as usize,label.as_ptr());
}
unsafe fn popup()->H {
    let menu=CreatePopupMenu();
    if menu!=0 {
        item(menu,TOGGLE,if HIDDEN {"Göstergeyi göster"} else {"Göstergeyi gizle"});
        AppendMenuW(menu,0x800,0,core::ptr::null());
        item(menu,EXIT,"Çıkış");
    }
    menu
}

pub unsafe fn event(hwnd:H,w:usize,l:isize) {
    let id=(l as u32)>>16;
    let event=l as u16;
    if id!=ID && !(id==0 && w==ID as usize){return}
    match event {
        0x400|0x401|0x202 if event!=0x202 || id==0 => toggle(hwnd),
        0x7B|0x205 if event!=0x205 || id==0 => {
            if BUSY {return}
            let menu=popup();
            if menu==0 {return}
            BUSY=true;
            let mut pt=[w as i16 as i32,(w>>16) as i16 as i32];
            if id==0 || pt==[-1,-1] {GetCursorPos(&mut pt);}
            SetForegroundWindow(hwnd);
            // Return the selected command, support right-click and align above the pointer.
            let action=TrackPopupMenu(menu,0x1A2,pt[0],pt[1],0,hwnd,0);
            DestroyMenu(menu);
            crate::PostMessageA(hwnd,0,0,0);
            BUSY=false;
            match action {
                EXIT=>{crate::PostMessageA(hwnd,crate::WM_CLOSE,0,0);}
                TOGGLE=>toggle(hwnd),
                _=>{Shell_NotifyIconW(3,&data(hwnd));}
            }
        }
        _=>{}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[repr(C)]
    struct Identifier {size:u32,owner:H,id:u32,guid:[u32;4]}
    #[link(name="shell32")]
    extern "system" {
        fn Shell_NotifyIconGetRect(info:*const Identifier,rect:*mut [i32;4])->i32;
    }
    #[test]
    #[ignore]
    fn registered_icon(){
        unsafe {
            let owner=crate::FindWindowA(crate::CLASS.as_ptr(),core::ptr::null());
            assert_ne!(owner,0);
            let icon=Identifier{size:size_of::<Identifier>() as u32,owner,id:ID,guid:[0;4]};
            let mut rect=[0;4];
            let hr=Shell_NotifyIconGetRect(&icon,&mut rect);
            println!("Shell_NotifyIconGetRect {hr:#x} rect={rect:?}");
            assert!(hr>=0);
        }
    }
    #[link(name="user32")]
    extern "system" {
        fn GetMenuItemCount(menu:H)->i32;
        fn GetMenuItemID(menu:H,index:i32)->u32;
    }
    #[test]
    fn menu_and_icon(){
        unsafe {
            let m=popup();
            assert_eq!(GetMenuItemCount(m),3);
            assert_eq!(GetMenuItemID(m,0),TOGGLE);
            assert_eq!(GetMenuItemID(m,2),EXIT);
            DestroyMenu(m);
            let (and,pixels)=bitmap();
            let h=CreateIcon(0,16,16,1,32,and.as_ptr(),pixels.as_ptr().cast());
            assert_ne!(h,0);
            DestroyIcon(h);
        }
    }
}
