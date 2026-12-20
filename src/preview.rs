// Offscreen test only. These file operations are absent from the release binary.
use super::*;
#[link(name="gdi32")]
extern "system" {
    fn CreateDIBSection(dc:H, info:*const [i32;10],kind:u32,bits:*mut *mut u8,section:H,offset:u32)->H;
    fn GdiFlush()->i32;
}

#[test]
#[ignore]
fn preview() {
    for (dpi,dark) in [(96,false),(120,true),(144,false),(192,true)] {
        let (w,h)=(px(crate::WIDTH,dpi),px(36,dpi));
        let d=Display{values:[Some(7),Some(43),Some(100),Some(12),Some(0)],rates:Some([8_750_000,934_000]),dpi,dark};
        unsafe {
            let dc=CreateCompatibleDC(0);
            let mut bits=core::ptr::null_mut();
            let info=[40,w,-h,(32<<16)+1,0,0,0,0,0,0];
            let bmp=CreateDIBSection(dc,&info,0,&mut bits,0,0);
            assert!(bmp!=0 && dc!=0);
            let old=SelectObject(dc,bmp);
            compose(dc,d,w,h);
            GdiFlush();
            let data=core::slice::from_raw_parts(bits,(w*h*4) as usize);
            let mut out=vec![0u8;54];
            out[..2].copy_from_slice(b"BM");
            out[2..6].copy_from_slice(&(54+w*h*4).to_le_bytes());
            out[10]=54;
            for (i,k) in info.iter().enumerate() {
                out[14+4*i..18+4*i].copy_from_slice(&k.to_le_bytes());
            }
            for pixel in data.chunks_exact(4) {
                let backdrop=if dark {[24,22,21,255]}else{[252,239,223,255]};
                out.extend_from_slice(if pixel[..3]==[255,0,255] {&backdrop} else {pixel});
            }
            std::fs::write(format!("target/preview-{dpi}.bmp"),out).unwrap();
            SelectObject(dc,old);
            DeleteObject(bmp);
            DeleteDC(dc);
        }
    }
}
