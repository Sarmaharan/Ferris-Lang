use crate::environment::Value;

#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(u8)]
pub enum OpCode {
    Constant,
    Nil,
    True,
    False,
    Add,
    Subtract,
    Multiply,
    Divide,
    Negate,
    Modulo,
    Equal,
    NotEqual,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
    Not,
    GetGlobal,
    SetGlobal,
    GetLocal,
    SetLocal,
    Jump,
    JumpIfFalse,
    Loop,
    Call,
    Return,
    Pop,
    Print,
}

impl TryFrom<u8> for OpCode {
    type Error = ();
    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            x if x == OpCode::Constant as u8 => Ok(OpCode::Constant),
            x if x == OpCode::Nil as u8 => Ok(OpCode::Nil),
            x if x == OpCode::True as u8 => Ok(OpCode::True),
            x if x == OpCode::False as u8 => Ok(OpCode::False),
            x if x == OpCode::Add as u8 => Ok(OpCode::Add),
            x if x == OpCode::Subtract as u8 => Ok(OpCode::Subtract),
            x if x == OpCode::Multiply as u8 => Ok(OpCode::Multiply),
            x if x == OpCode::Divide as u8 => Ok(OpCode::Divide),
            x if x == OpCode::Negate as u8 => Ok(OpCode::Negate),
            x if x == OpCode::Modulo as u8 => Ok(OpCode::Modulo),
            x if x == OpCode::Equal as u8 => Ok(OpCode::Equal),
            x if x == OpCode::NotEqual as u8 => Ok(OpCode::NotEqual),
            x if x == OpCode::Less as u8 => Ok(OpCode::Less),
            x if x == OpCode::LessEqual as u8 => Ok(OpCode::LessEqual),
            x if x == OpCode::Greater as u8 => Ok(OpCode::Greater),
            x if x == OpCode::GreaterEqual as u8 => Ok(OpCode::GreaterEqual),
            x if x == OpCode::Not as u8 => Ok(OpCode::Not),
            x if x == OpCode::GetGlobal as u8 => Ok(OpCode::GetGlobal),
            x if x == OpCode::SetGlobal as u8 => Ok(OpCode::SetGlobal),
            x if x == OpCode::GetLocal as u8 => Ok(OpCode::GetLocal),
            x if x == OpCode::SetLocal as u8 => Ok(OpCode::SetLocal),
            x if x == OpCode::Jump as u8 => Ok(OpCode::Jump),
            x if x == OpCode::JumpIfFalse as u8 => Ok(OpCode::JumpIfFalse),
            x if x == OpCode::Loop as u8 => Ok(OpCode::Loop),
            x if x == OpCode::Call as u8 => Ok(OpCode::Call),
            x if x == OpCode::Return as u8 => Ok(OpCode::Return),
            x if x == OpCode::Pop as u8 => Ok(OpCode::Pop),
            x if x == OpCode::Print as u8 => Ok(OpCode::Print),
            _ => Err(()),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Chunk {
    pub code: Vec<u8>,
    pub constants: Vec<Value>,
    pub lines: Vec<usize>,
}

impl Chunk {
    pub fn new() -> Chunk {
        Chunk { code: Vec::new(), constants: Vec::new(), lines: Vec::new() }
    }

    pub fn write(&mut self, byte: u8, line: usize) {
        self.code.push(byte);
        self.lines.push(line);
    }

    pub fn write_opcode(&mut self, opcode: OpCode, line: usize) {
        self.write(opcode as u8, line);
    }

    pub fn add_constant(&mut self, value: Value) -> usize {
        self.constants.push(value);
        self.constants.len() - 1
    }

    pub fn write_constant(&mut self, value: Value, line: usize) -> usize {
        let index = self.add_constant(value);
        self.write_opcode(OpCode::Constant, line);
        self.write(index as u8, line);
        index
    }

    pub fn disassemble(&self, name: &str) {
        println!("== {} ==", name);
        let mut offset = 0;
        while offset < self.code.len() {
            offset = self.disassemble_instruction(offset);
        }
    }

    pub fn disassemble_instruction(&self, offset: usize) -> usize {
        print!("{:04} ", offset);
        if offset > 0 && self.lines[offset] == self.lines[offset - 1] {
            print!("   | ");
        } else {
            print!("{:4} ", self.lines[offset]);
        }

        let instruction = self.code[offset];
        match OpCode::try_from(instruction) {
            Ok(opcode) => match opcode {
                OpCode::Constant => {
                    let idx = self.code[offset + 1] as usize;
                    println!("CONSTANT {:4} '{:?}'", idx, self.constants[idx]);
                    offset + 2
                }
                OpCode::GetGlobal | OpCode::SetGlobal => {
                    let idx = self.code[offset + 1] as usize;
                    println!("{:?} {:4} '{:?}'", opcode, idx, self.constants[idx]);
                    offset + 2
                }
                OpCode::GetLocal | OpCode::SetLocal => {
                    let slot = self.code[offset + 1] as usize;
                    println!("{:?} {:4}", opcode, slot);
                    offset + 2
                }
                OpCode::Jump | OpCode::JumpIfFalse => {
                    let jump = u16::from_be_bytes([self.code[offset + 1], self.code[offset + 2]]) as usize;
                    println!("{:?} -> {}", opcode, offset + 3 + jump);
                    offset + 3
                }
                OpCode::Loop => {
                    let back = u16::from_be_bytes([self.code[offset + 1], self.code[offset + 2]]) as usize;
                    println!("LOOP -> {}", offset + 3 - back);
                    offset + 3
                }
                OpCode::Call => {
                    let arg_count = self.code[offset + 1];
                    println!("CALL {:4}", arg_count);
                    offset + 2
                }
                simple => { println!("{:?}", simple); offset + 1 }
            },
            Err(_) => { println!("Unknown opcode: {}", instruction); offset + 1 }
        }
    }
}
