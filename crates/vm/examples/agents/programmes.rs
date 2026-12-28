const HALT: u8 = 0x00;
const PUSHI16: u8 = 0x02;
const DUP: u8 = 0x04;
const ADD: u8 = 0x10;
const NOT: u8 = 0x23;
const AND: u8 = 0x24;
const LOAD: u8 = 0x32;
const STORE: u8 = 0x33;
const ACT: u8 = 0x61;
const TRACE: u8 = 0xf0;

const MOVE: u8 = 0;

fn walker() -> Vec<u8> {
    let mut code = vec![LOAD, 0, PUSHI16, 0, 3, AND];
    code.extend([DUP, ACT, MOVE, DUP, TRACE]);
    code.extend([NOT, ADD, PUSHI16, 0, 3, AND, STORE, 0, HALT]);
    code
}

pub fn agents() -> Vec<(&'static str, Vec<u8>)> {
    vec![("idler", vec![HALT]), ("walker", walker())]
}
