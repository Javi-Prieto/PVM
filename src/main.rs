pub use crate::cpu::system as CPUSystem;

pub mod definitions;
pub mod ram;
pub mod cpu;

fn main() {
    //let instructions:Vec<i32> = vec![definitions::PUSH, 1, definitions::PUSH, 2, definitions::ADD, definitions::PUSH, 4,definitions::POP,definitions::END];
    let instructions:Vec<i32> = vec![definitions::PUSH, 7,definitions::PUSH, 12, definitions::DUP,definitions::END];
    match CPUSystem::compile(instructions){
        Ok(res_stack) => println!("{:?}", res_stack),
        Err(error) => println!("{}",error) 
    };
}


