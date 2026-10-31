pub struct Bitmap {
    pub dest_left: i32,
    pub dest_top: i32,
    pub dest_right: i32,
    pub dest_bottom: i32,
    pub width: i32,
    pub height: i32,
    pub bits_per_pixel: i32,
    pub data: Vec<u8>,
}

impl Bitmap {
    /// Convert the bitmap's pixel data to RGBA (top-down).
    ///
    /// 16-bit pixels are big-endian on the wire (matching grdp): RGB565 for
    /// 16 bpp sources, RGB555 for 15 bpp sources.  Truncated/corrupt data
    /// converts only the complete pixels available instead of panicking;
    /// unsupported depths (1/4/8 bpp indexed) leave the buffer zeroed.
    pub fn to_rgba(&self) -> Vec<u8> {
        let pixels = (self.width.max(0) as usize) * (self.height.max(0) as usize);
        let mut out = vec![0u8; pixels * 4];
        match self.bits_per_pixel {
            32 => {
                let n = pixels.min(self.data.len() / 4);
                for i in 0..n {
                    let b = self.data[i * 4];
                    let g = self.data[i * 4 + 1];
                    let r = self.data[i * 4 + 2];
                    out[i * 4] = r;
                    out[i * 4 + 1] = g;
                    out[i * 4 + 2] = b;
                    out[i * 4 + 3] = 255;
                }
            }
            24 => {
                let n = pixels.min(self.data.len() / 3);
                for i in 0..n {
                    let b = self.data[i * 3];
                    let g = self.data[i * 3 + 1];
                    let r = self.data[i * 3 + 2];
                    out[i * 4] = r;
                    out[i * 4 + 1] = g;
                    out[i * 4 + 2] = b;
                    out[i * 4 + 3] = 255;
                }
            }
            16 => {
                // RGB565, big-endian on the wire.
                let n = pixels.min(self.data.len() / 2);
                for i in 0..n {
                    let v = u16::from_be_bytes([self.data[i * 2], self.data[i * 2 + 1]]);
                    let r = ((v >> 11) & 0x1F) as u8;
                    let g = ((v >> 5) & 0x3F) as u8;
                    let b = (v & 0x1F) as u8;
                    out[i * 4] = (r << 3) | (r >> 2);
                    out[i * 4 + 1] = (g << 2) | (g >> 4);
                    out[i * 4 + 2] = (b << 3) | (b >> 2);
                    out[i * 4 + 3] = 255;
                }
            }
            15 => {
                // RGB555, big-endian on the wire.
                let n = pixels.min(self.data.len() / 2);
                for i in 0..n {
                    let v = u16::from_be_bytes([self.data[i * 2], self.data[i * 2 + 1]]);
                    let r = ((v >> 10) & 0x1F) as u8;
                    let g = ((v >> 5) & 0x1F) as u8;
                    let b = (v & 0x1F) as u8;
                    out[i * 4] = (r << 3) | (r >> 2);
                    out[i * 4 + 1] = (g << 3) | (g >> 2);
                    out[i * 4 + 2] = (b << 3) | (b >> 2);
                    out[i * 4 + 3] = 255;
                }
            }
            _ => {}
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bm(bpp: i32, data: &[u8]) -> Bitmap {
        Bitmap {
            dest_left: 0,
            dest_top: 0,
            dest_right: 0,
            dest_bottom: 0,
            width: 1,
            height: 1,
            bits_per_pixel: bpp,
            data: data.to_vec(),
        }
    }

    // 15 bpp sources must decode as RGB555 (5-5-5), not RGB565.
    // RGB555 pure red 0x7C00, big-endian on the wire.
    #[test]
    fn test_to_rgba_15bpp() {
        let out = bm(15, &[0x7C, 0x00]).to_rgba();
        assert_eq!(out, vec![0xFF, 0x00, 0x00, 0xFF]);
    }

    // 16 bpp sources stay RGB565 (5-6-5).  RGB565 pure green 0x07E0.
    #[test]
    fn test_to_rgba_16bpp() {
        let out = bm(16, &[0x07, 0xE0]).to_rgba();
        assert_eq!(out, vec![0x00, 0xFF, 0x00, 0xFF]);
    }

    // Truncated data must not panic; missing pixels stay zeroed.
    #[test]
    fn test_to_rgba_truncated() {
        let mut b = bm(32, &[0x01, 0x02, 0x03, 0x04]);
        b.width = 4; // claims 4 pixels but only 1 is present
        let out = b.to_rgba();
        assert_eq!(out.len(), 16);
        assert_eq!(&out[0..4], &[0x03, 0x02, 0x01, 0xFF]);
        assert_eq!(&out[4..16], &[0u8; 12]);
    }

    // Unsupported depths return a zeroed buffer without panicking.
    #[test]
    fn test_to_rgba_unsupported_depth() {
        let mut b = bm(8, &[1, 2, 3]);
        b.width = 2;
        b.height = 2;
        let out = b.to_rgba();
        assert_eq!(out, vec![0u8; 16]);
    }
}
