pub mod system {
    pub use crate::definitions;
    pub fn compile(instructions: Vec<i32>) -> Result<Vec<i32>, String>{
        let mut res_stack: Vec<i32> = Vec::new();
        let mut instruction_pointer: usize = 0;
        let mut is_end = false;
        while instruction_pointer <= instructions.len() && !is_end{
            let instruction = instructions[instruction_pointer];
            match instruction {
                definitions::PUSH => {
                    instruction_pointer += 1;
                    res_stack.insert(0,instructions[instruction_pointer]);
                },
                definitions::ADD => {
                    match add(res_stack) {
                        Ok(stack) => res_stack = stack,
                        Err(error) => return Err(error)
                    }
                },
                definitions::END => {
                    is_end = true;
                }
                _ => ()
            }
            instruction_pointer += 1;
        }
        return Ok(res_stack);
    }

    fn add(mut res_stack:  Vec<i32>)->  Result<Vec<i32>, String>{
        if res_stack.len() < 2 {
            return Err("Not enough arguments in the stack".to_string());
        }
        let a = res_stack.pop().unwrap();
        let b = res_stack.pop().unwrap();
        res_stack.insert(0,a+b);
        return Ok(res_stack);
    }
}

    
#[cfg(test)]
mod cpu_tests {
    use crate::cpu;
    use crate::definitions;

    #[test]
    fn test_push(){
        let instructions:Vec<i32> = vec![definitions::PUSH, 1, definitions::END];
        let resulting_stack = cpu::system::compile(instructions).unwrap();
        assert_eq!(resulting_stack.len(), 1);
        assert_eq!(resulting_stack.get(0).unwrap(), &1);
    }

    #[test]
    fn test_add(){
        let instructions:Vec<i32> = vec![definitions::PUSH, 1, definitions::PUSH, 2, definitions::PUSH, 4,definitions::ADD,definitions::END];
        let resulting_stack = cpu::system::compile(instructions).unwrap();
        assert_eq!(resulting_stack.len(), 2);
        assert_eq!(resulting_stack.get(0).unwrap(), &3);
        assert_eq!(resulting_stack.get(1).unwrap(), &4);
    }
    #[test]
    fn test_add_fail(){
        let instructions:Vec<i32> = vec![definitions::PUSH, 4,definitions::ADD,definitions::END];
        let resulting_error = cpu::system::compile(instructions).unwrap_err();
        assert_eq!(resulting_error, "Not enough arguments in the stack".to_string());
    }
}
