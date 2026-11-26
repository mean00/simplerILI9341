use super::Ili9341;
#[cfg(feature = "sim")]
extern crate std;

impl<'a> Ili9341<'a> {
    pub fn inner_loop_2c(
        &mut self,
        w: usize,
        h: usize,
        left: usize,
        line_size: usize,
        fg: u16,
        bg: u16,
        p: &[u8],
    ) {
        panic!("No heatshrink!");
    }
    pub fn inner_loop_1c(
        &mut self,
        w: usize,
        h: usize,
        left: usize,
        line_size: usize,
        fg: u16,
        bg: u16,
        p: &[u8],
    ) {
        panic!("No heatshrink!");
    }
}
