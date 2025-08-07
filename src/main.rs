pub use crate::cpu::system as CPUSystem;
pub use crate::interpreter::file_interpreter;

pub mod definitions;
pub mod ram;
pub mod cpu;
pub mod interpreter;
fn main() {
    let args_it: Vec<String> = std::env::args().collect();
    let binding = "no file provided".to_string();
    let file_name = args_it.get(1).unwrap_or(&binding).as_str();
    let res_instr = file_interpreter::interprete_file("C:/Users/jpoja/Documents/Projects/ZtE/PVM/test_loop.pasm".to_string());
    match res_instr {
        Ok(instr) => {
            match CPUSystem::compile(instr){
                Ok(res_stack) => println!("{:?}", res_stack),
                Err(error) => println!("{}",error)
            }; 
        },
        Err(err) => {println!("{}", err); }
    };
}


