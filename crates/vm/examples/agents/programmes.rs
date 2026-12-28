const HALT: u8 = 0x00;

pub fn agents() -> Vec<(&'static str, Vec<u8>)> {
    vec![("idler", vec![HALT])]
}
