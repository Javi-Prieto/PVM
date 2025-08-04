/// Those are the different operations that could be done over the stack
pub const PUSH:i32 = 0xFF;
pub const POP:i32 = 0xFE;
pub const DUP:i32 = 0xFD;
pub const ADD:i32 = 0xFC;
pub const SUB:i32 = 0xFB;
pub const MUL:i32 = 0xFA;
pub const DIV:i32 = 0xF9;
pub const NOT:i32 = 0xF8;
pub const AND:i32 = 0xF7;
pub const OR:i32 = 0xF6;
pub const ISEQ:i32 = 0xF5;
pub const ISGT:i32 = 0xF4;
pub const ISGE:i32 = 0xF3;
pub const JMP:i32 = 0xF2;
pub const JIF:i32 = 0xF1;
pub const LOAD:i32 = 0xF0;
pub const STORE:i32 = 0xEF;
pub const END: i32 = 0xEE;


