const HALT: u8 = 0x00;
const PUSHI16: u8 = 0x02;
const DROP: u8 = 0x03;
const DUP: u8 = 0x04;
const ADD: u8 = 0x10;
const NOT: u8 = 0x23;
const AND: u8 = 0x24;
const OR: u8 = 0x25;
const BNOT: u8 = 0x29;
const LOAD: u8 = 0x32;
const STORE: u8 = 0x33;
const JZ: u8 = 0x41;
const JNZ: u8 = 0x42;
const JUMPDEST: u8 = 0x43;
const SENSE: u8 = 0x60;
const ACT: u8 = 0x61;
const TRACE: u8 = 0xf0;

const MOVE: u8 = 0;
const TAKE: u8 = 1;
const RESSOURCES: u8 = 4;
const OBSTACLES: u8 = 8;
const RESSOURCES_VOISINES: u8 = 9;
const AGENTS_VOISINS: u8 = 13;

fn walker() -> Vec<u8> {
    let mut code = vec![LOAD, 0, PUSHI16, 0, 3, AND];
    code.extend([DUP, ACT, MOVE, DUP, TRACE]);
    code.extend([NOT, ADD, PUSHI16, 0, 3, AND, STORE, 0, HALT]);
    code
}

fn collector() -> Vec<u8> {
    let mut code = vec![SENSE, RESSOURCES, DUP, TRACE];
    code.extend([JZ, 0, 6, PUSHI16, 0, 0, ACT, TAKE, TRACE]);
    code.extend([JUMPDEST, HALT]);
    code
}

fn agir_si_non_nul(code: &mut Vec<u8>, action: u8, argument: u8) {
    code.extend([JZ, 0, 7]);
    code.extend([PUSHI16, 0, argument, ACT, action, TRACE, HALT]);
    code.push(JUMPDEST);
}

fn smart() -> Vec<u8> {
    let mut code = vec![SENSE, RESSOURCES];
    agir_si_non_nul(&mut code, TAKE, 0);

    code.extend([SENSE, OBSTACLES, SENSE, AGENTS_VOISINS, OR, BNOT]);
    code.extend([PUSHI16, 0, 15, AND]);
    code.extend([DUP, SENSE, RESSOURCES_VOISINES, AND]);
    code.extend([DUP, JNZ, 0, 1, DROP, JUMPDEST]);

    for direction in 0..4 {
        code.extend([DUP, PUSHI16, 0, 1 << direction, AND]);
        agir_si_non_nul(&mut code, MOVE, direction);
    }
    code.push(HALT);
    code
}

pub fn agents() -> Vec<(&'static str, Vec<u8>)> {
    vec![
        ("idler", vec![HALT]),
        ("walker", walker()),
        ("collector", collector()),
        ("smart", smart()),
    ]
}
