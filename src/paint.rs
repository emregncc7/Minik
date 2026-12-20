use crate::{Display,H,KEY,WIDTH,palette,percent,pets,friends,rate};
use core::mem::zeroed;
#[cfg(test)]
#[path="preview.rs"]
mod preview;

#[repr(C)]
struct Paint {dc:H,erase:i32,rect:[i32;4],restore:i32,inc:i32,data:[u8;32]}

#[link(name="user32")]
extern "system" {
    fn BeginPaint(h:H,p:*mut Paint)->H;
    fn EndPaint(h:H,p:*const Paint)->i32;
    fn FillRect(dc:H,rect:*const [i32;4],brush:H)->i32;
    fn DrawTextA(dc:H,text:*const u8,len:i32,rect:*mut [i32;4],flags:u32)->i32;
}
#[link(name="gdi32")]
extern "system" {
    fn CreateCompatibleDC(dc:H)->H;
    fn CreateCompatibleBitmap(dc:H,w:i32,h:i32)->H;
    fn DeleteDC(dc:H)->i32;
    fn SaveDC(dc:H)->i32;
    fn RestoreDC(dc:H,index:i32)->i32;
    fn DeleteObject(obj:H)->i32;
    fn SelectObject(dc:H,obj:H)->H;
    fn SetDCBrushColor(dc:H,rgb:u32)->u32;
    fn GetStockObject(id:i32)->H;
    fn GetCurrentObject(dc:H,kind:u32)->H;
    fn SetBkMode(dc:H,mode:i32)->i32;
    fn SetTextColor(dc:H,rgb:u32)->u32;
    fn RoundRect(dc:H,l:i32,t:i32,r:i32,b:i32,w:i32,h:i32)->i32;
    fn CreateFontA(height:i32,width:i32,angle:i32,orientation:i32,weight:i32,
        italic:u32,underline:u32,strike:u32,charset:u32,out:u32,clip:u32,
        quality:u32,pitch:u32,name:*const u8)->H;
    fn BitBlt(dst:H,x:i32,y:i32,w:i32,h:i32,src:H,sx:i32,sy:i32,op:u32)->i32;
}
fn color(rgb:u32)->u32 {rgb.swap_bytes()>>8}
pub fn px(n:i32,dpi:u32)->i32 {(n*dpi as i32+48)/96}

unsafe fn compose(dc:H,d:Display,w:i32,h:i32) {
    let s=|n|px(n,d.dpi);
    let (paper,ink,muted,line)=if d.dark {(0x24242E,0xFAF9FF,0xC2C0D3,0x454552)} else {(0xFCFBFF,0x27253B,0x625F76,0xE1DFEC)};
    let brush=GetStockObject(18); // DC_BRUSH
    SelectObject(dc,brush);
    SelectObject(dc,GetStockObject(8)); // NULL_PEN
    SetDCBrushColor(dc,KEY);
    FillRect(dc,&[0,0,w,h],brush);
    SetDCBrushColor(dc,color(paper));
    RoundRect(dc,0,0,w+1,h+1,s(24),s(24));
    SetBkMode(dc,1);
    let font=|height,weight|CreateFontA(-s(height),0,0,0,weight,0,0,0,1,0,0,4,0,b"Segoe UI\0".as_ptr());
    let small=font(10,600);
    let large=font(15,700);
    let original=GetCurrentObject(dc,6); // OBJ_FONT
    for (i,name) in [b"CPU",b"RAM",b"GPU",b"SSD",b"HDD"].iter().enumerate(){
        let base=i as i32*80;
        if i!=0 {
            SetDCBrushColor(dc,color(line));
            FillRect(dc,&[s(base),s(8),s(base+1),s(28)],brush);
        }
        let (sprite,tint)=if i<3 {(&pets::PETS[i],palette::PETS[i])}
            else {(&friends::FRIENDS[i-3],[0xFFE18C,0xB7E794][i-3])};
        for (r,row) in sprite.iter().enumerate(){
            let y=7+r as i32*2;
            for (c,b) in row.iter().enumerate(){
                let x=base+8+c as i32*2;
                let rgb=match *b {
                    b'#'=>0x383044, b'+'=>tint, b'*'=>0xF7849F, _=>continue,
                };
                SetDCBrushColor(dc,color(rgb));
                FillRect(dc,&[s(x),s(y),s(x+2),s(y+2)],brush);
            }
        }
        let x=s(base+31);
        let right=s(base+77);
        if original!=0 {SelectObject(dc,if small!=0 {small} else {original});}
        SetTextColor(dc,color(muted));
        DrawTextA(dc,name.as_ptr(),3,&mut [x,s(2),right,s(15)],0x25);
        if original!=0 {SelectObject(dc,if large!=0 {large} else {original});}
        SetTextColor(dc,color(ink));
        let (buf,n)=percent::label(d.values[i]);
        DrawTextA(dc,buf.as_ptr(),n,&mut [x,s(13),right,s(34)],0x25);
    }
    SetDCBrushColor(dc,color(line));
    FillRect(dc,&[s(400),s(8),s(401),s(28)],brush);
    let speed=font(12,600);
    if original!=0 && speed!=0 {SelectObject(dc,speed);}
    for i in 0..2 {
        let center=10+i as i32*16;
        let accent=match (d.dark,i) {
            (true,0)=>0x7FE2C5, (true,_)=>0xC5AFFB,
            (false,0)=>0x13836E, (false,_)=>0x7952C5,
        };
        SetDCBrushColor(dc,color(accent));
        // A stepped arrow, pointing down for received and up for sent bytes.
        for (r,half) in [1,1,1,1,1,5,4,3,2,1].iter().enumerate(){
            let y=center+if i==0 {r as i32-5} else {4-r as i32};
            FillRect(dc,&[s(416-half),s(y),s(416+half),s(y+1)],brush);
        }
        let (buf,n)=rate::label(d.rates.map(|rates|rates[i]));
        SetTextColor(dc,color(ink));
        DrawTextA(dc,buf.as_ptr(),n,&mut [s(428),s(center-8),s(498),s(center+8)],0x24);
    }
    if original!=0 {SelectObject(dc,original);}
    if speed!=0 {DeleteObject(speed);}
    if small!=0 {DeleteObject(small);}
    if large!=0 {DeleteObject(large);}
}
pub(super) unsafe fn draw(hwnd:H,d:Display) {
    let mut ps=zeroed();
    let dest=BeginPaint(hwnd,&mut ps);
    if dest==0 {return}
    let (w,h)=(px(WIDTH,d.dpi),px(36,d.dpi));
    let dc=CreateCompatibleDC(dest);
    let bitmap=CreateCompatibleBitmap(dest,w,h);
    let mut copied=false;
    if dc!=0 && bitmap!=0 {
        let prev=SelectObject(dc,bitmap);
        if prev!=0 {
            compose(dc,d,w,h);
            copied=BitBlt(dest,0,0,w,h,dc,0,0,0x00CC0020)!=0;
            SelectObject(dc,prev);
        }
    }
    DeleteObject(bitmap);
    DeleteDC(dc);
    if !copied && SaveDC(dest)!=0 {
        compose(dest,d,w,h);
        RestoreDC(dest,-1);
    }
    EndPaint(hwnd,&ps);
}
