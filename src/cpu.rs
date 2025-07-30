pub mod system {
    pub use crate::definitions;
    use crate::ram::system::RAMMEM;
    pub fn compile(instructions: Vec<i32>) -> Result<Vec<i32>, String>{
        let mut res_stack: Vec<i32> = Vec::new();
        let mut instruction_pointer: usize = 0;
        let mut is_end = false;
        let mut mem: RAMMEM = RAMMEM::new();
        while instruction_pointer <= instructions.len() && !is_end{
            let instruction = instructions[instruction_pointer];
            match instruction {
                // Stack Management Operations
                definitions::PUSH => {
                    instruction_pointer += 1;
                    res_stack.insert(0,instructions[instruction_pointer]);
                },
                definitions::POP => {
                    match pop_back(res_stack, instruction_pointer) {
                        Ok(stack) => res_stack = stack,
                        Err(error) => return Err(error)
                    }
                },
                definitions::DUP => {
                    match dup(res_stack, instruction_pointer) {
                        Ok(stack) => res_stack = stack,
                        Err(error) => return Err(error)
                    }
                },

                // Stack Operations
                definitions::ADD => {
                    match add(res_stack,instruction_pointer) {
                        Ok(stack) => res_stack = stack,
                        Err(error) => return Err(error)
                    }
                },
                definitions::SUB => {
                    match sub(res_stack,instruction_pointer) {
                        Ok(stack) => res_stack = stack,
                        Err(error) => return Err(error)
                    }
                },
                definitions::MUL => {
                    match mul(res_stack,instruction_pointer) {
                        Ok(stack) => res_stack = stack,
                        Err(error) => return Err(error)
                    }
                },
                definitions::DIV => {
                    match div(res_stack,instruction_pointer) {
                        Ok(stack) => res_stack = stack,
                        Err(error) => return Err(error)
                    }
                },

               // Boolean operations
                definitions::NOT => {
                    match not(res_stack,instruction_pointer) {
                        Ok(stack) => res_stack = stack,
                        Err(error) => return Err(error)
                    }
                },
                definitions::AND => {
                    match and(res_stack,instruction_pointer) {
                        Ok(stack) => res_stack = stack,
                        Err(error) => return Err(error)
                    }
                },
                definitions::OR => {
                    match or(res_stack,instruction_pointer) {
                        Ok(stack) => res_stack = stack,
                        Err(error) => return Err(error)
                    }
                },
                definitions::ISEQ => {
                    match iseq(res_stack,instruction_pointer) {
                        Ok(stack) => res_stack = stack,
                        Err(error) => return Err(error)
                    }
                },
                definitions::ISGT => {
                    match isgt(res_stack,instruction_pointer) {
                        Ok(stack) => res_stack = stack,
                        Err(error) => return Err(error)
                    }
                },
                definitions::ISGE => {
                    match isge(res_stack,instruction_pointer) {
                        Ok(stack) => res_stack = stack,
                        Err(error) => return Err(error)
                    }
                },

                // Code management operations
                definitions::JMP => {
                    instruction_pointer+= 1;
                    instruction_pointer = instructions[instruction_pointer] as usize - 1;
                },
                
                definitions::JIF => {
                    if res_stack.len() < 1 {
                        return Err("Not enough arguments in the stack, for the command JIF in line ".to_string()+&(instruction_pointer+1).to_string());
                    }
                    let a =  res_stack.remove(0);
                    if a != 0 {
                        instruction_pointer+= 1;
                        instruction_pointer = instructions[instruction_pointer] as usize - 1;
                    }
                }

                // Memory operations
                definitions::LOAD => {
                    instruction_pointer += 1;
                    if instruction_pointer >= instructions.len() {
                        return Err("Not enough arguments in the stack, for the command LOAD.".to_string());
                    }
                    let loaded_value = match mem.get_or_default(instructions[instruction_pointer]){
                        Ok(val) => val,
                        Err(err) => {return Err(err.to_string()) }
                    };
                    res_stack.insert(0, loaded_value);
                }

                definitions::STORE => {
                    instruction_pointer += 1;
                    if res_stack.is_empty() {
                        return Err("Not enough arguments in the stack, for the command STORE in line ".to_string()+&(instruction_pointer+1).to_string());
                    }
                    if instruction_pointer >= instructions.len() {
                        return Err("Not enough arguments in the stack, for the command STORE.".to_string());
                    }
                    let to_store = res_stack.remove(0);
                    match mem.push(instructions[instruction_pointer], to_store) {
                        Ok(()) => {},
                        Err(err) => return Err(err.to_string())
                    }
                }

                definitions::END => {
                    is_end = true;
                }
                _ => ()
            }
            instruction_pointer += 1;
        }
        return Ok(res_stack);
    }

    fn add(mut res_stack:  Vec<i32>, instruction_index: usize)->  Result<Vec<i32>, String>{
        if res_stack.len() < 2 {
            return Err("Not enough arguments in the stack, for the command ADD in line ".to_string()+&(instruction_index+1).to_string());
        }
        let a =  res_stack.remove(0);
        let b = res_stack.remove(0);
        res_stack.insert(0,a+b);
        return Ok(res_stack);
    }
    
    fn sub(mut res_stack:  Vec<i32>, instruction_index: usize)->  Result<Vec<i32>, String>{
        if res_stack.len() < 2 {
            return Err("Not enough arguments in the stack, for the command SUB in line ".to_string()+&(instruction_index+1).to_string());
        }
        let a =  res_stack.remove(0);
        let b = res_stack.remove(0);
        res_stack.insert(0,a-b);
        return Ok(res_stack);
    }
    
    fn mul(mut res_stack:  Vec<i32>, instruction_index: usize)->  Result<Vec<i32>, String>{
        if res_stack.len() < 2 {
            return Err("Not enough arguments in the stack, for the command MUL in line ".to_string()+&(instruction_index+1).to_string());
        }
        let a =  res_stack.remove(0);
        let b = res_stack.remove(0);
        res_stack.insert(0,a*b);
        return Ok(res_stack);
    }
    
    fn div(mut res_stack:  Vec<i32>, instruction_index: usize)->  Result<Vec<i32>, String>{
        if res_stack.len() < 2 {
            return Err("Not enough arguments in the stack, for the command DIV in line ".to_string()+&(instruction_index+1).to_string());
        }
        let a =  res_stack.remove(0);
        let b = res_stack.remove(0);
        res_stack.insert(0,a/b);
        return Ok(res_stack);
    }

   fn pop_back(mut res_stack: Vec<i32>, instruction_index: usize) ->  Result<Vec<i32>, String>{
        if res_stack.is_empty() {
            return Err("Not enough arguments in the stack, for the command POP in line ".to_string()+&(instruction_index+1).to_string());
        }
        res_stack.remove(0);
        Ok(res_stack)
    } 
    
   fn dup(mut res_stack: Vec<i32>, instruction_index: usize) ->  Result<Vec<i32>, String>{
        if res_stack.is_empty() {
            return Err("Not enough arguments in the stack, for the command POP in line ".to_string()+&(instruction_index+1).to_string());
        }
        let to_dup = res_stack.get(0).unwrap();
        res_stack.insert(0, *to_dup);
        Ok(res_stack)
    } 
    
    fn not(mut res_stack: Vec<i32>, instruction_index: usize) ->  Result<Vec<i32>, String>{
        if res_stack.is_empty() {
            return Err("Not enough arguments in the stack, for the command NOT in line ".to_string()+&(instruction_index+1).to_string());
        }
        let result = res_stack.remove(0);
        if result != 0 {
            res_stack.insert(0, 0);            
        }else{
            res_stack.insert(0, 1);            
        }
        Ok(res_stack)
    } 
    
    fn and(mut res_stack: Vec<i32>, instruction_index: usize) ->  Result<Vec<i32>, String>{
        if res_stack.len() < 2 {
            return Err("Not enough arguments in the stack, for the command AND in line ".to_string()+&(instruction_index+1).to_string());
        }
        let a = res_stack.remove(0);
        let b = res_stack.remove(0);
        if a != 0 && b != 0{
            res_stack.insert(0, 1);            
        }else{
            res_stack.insert(0, 0);            
        }
        Ok(res_stack)
    }

    fn or(mut res_stack: Vec<i32>, instruction_index: usize) ->  Result<Vec<i32>, String>{
        if res_stack.len() < 2 {
            return Err("Not enough arguments in the stack, for the command OR in line ".to_string()+&(instruction_index+1).to_string());
        }
        let a = res_stack.remove(0);
        let b = res_stack.remove(0);
        if a != 0 || b != 0{
            res_stack.insert(0, 1);            
        }else{
            res_stack.insert(0, 0);            
        }
        Ok(res_stack)
    }
    
    fn iseq(mut res_stack: Vec<i32>, instruction_index: usize) ->  Result<Vec<i32>, String>{
        if res_stack.len() < 2 {
            return Err("Not enough arguments in the stack, for the command ISEQ in line ".to_string()+&(instruction_index+1).to_string());
        }
        let a = res_stack.remove(0);
        let b = res_stack.remove(0);
        if a == b{
            res_stack.insert(0, 1);            
        }else{
            res_stack.insert(0, 0);            
        }
        Ok(res_stack)
    } 
    
    fn isgt(mut res_stack: Vec<i32>, instruction_index: usize) ->  Result<Vec<i32>, String>{
        if res_stack.len() < 2 {
            return Err("Not enough arguments in the stack, for the command ISGT in line ".to_string()+&(instruction_index+1).to_string());
        }
        let a = res_stack.remove(0);
        let b = res_stack.remove(0);
        if a > b{
            res_stack.insert(0, 1);            
        }else{
            res_stack.insert(0, 0);            
        }
        Ok(res_stack)
    } 
    
    fn isge(mut res_stack: Vec<i32>, instruction_index: usize) ->  Result<Vec<i32>, String>{
        if res_stack.len() < 2 {
            return Err("Not enough arguments in the stack, for the command ISGE in line ".to_string()+&(instruction_index+1).to_string());
        }
        let a = res_stack.remove(0);
        let b = res_stack.remove(0);
        if a >= b{
            res_stack.insert(0, 1);            
        }else{
            res_stack.insert(0, 0);            
        }
        Ok(res_stack)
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
        assert_eq!(resulting_stack.get(0).unwrap(), &6);
        assert_eq!(resulting_stack.get(1).unwrap(), &1);
    }
    #[test]
    fn test_add_fail(){
        let instructions:Vec<i32> = vec![definitions::PUSH, 4,definitions::ADD,definitions::END];
        let resulting_error = cpu::system::compile(instructions).unwrap_err();
        assert_eq!(resulting_error, "Not enough arguments in the stack, for the command ADD in line 3".to_string());
    }
    
    #[test]
    fn test_sub(){
        let instructions:Vec<i32> = vec![definitions::PUSH, 82, definitions::PUSH, 2, definitions::PUSH, 4,definitions::SUB,definitions::END];
        let resulting_stack = cpu::system::compile(instructions).unwrap();
        assert_eq!(resulting_stack.len(), 2);
        assert_eq!(resulting_stack.get(0).unwrap(), &2);
        assert_eq!(resulting_stack.get(1).unwrap(), &82);
    }
    #[test]
    fn test_sub_fail(){
        let instructions:Vec<i32> = vec![definitions::PUSH, 4,definitions::SUB,definitions::END];
        let resulting_error = cpu::system::compile(instructions).unwrap_err();
        assert_eq!(resulting_error, "Not enough arguments in the stack, for the command SUB in line 3".to_string());
    }
    
    #[test]
    fn test_mul(){
        let instructions:Vec<i32> = vec![definitions::PUSH, 82, definitions::PUSH, 2, definitions::PUSH, 4,definitions::MUL,definitions::END];
        let resulting_stack = cpu::system::compile(instructions).unwrap();
        assert_eq!(resulting_stack.len(), 2);
        assert_eq!(resulting_stack.get(0).unwrap(), &8);
        assert_eq!(resulting_stack.get(1).unwrap(), &82);
    }
    #[test]
    fn test_mul_fail(){
        let instructions:Vec<i32> = vec![definitions::PUSH, 4,definitions::MUL,definitions::END];
        let resulting_error = cpu::system::compile(instructions).unwrap_err();
        assert_eq!(resulting_error, "Not enough arguments in the stack, for the command MUL in line 3".to_string());
    }
    
    #[test]
    fn test_div(){
        let instructions:Vec<i32> = vec![definitions::PUSH, 82, definitions::PUSH, 2, definitions::PUSH, 4,definitions::DIV,definitions::END];
        let resulting_stack = cpu::system::compile(instructions).unwrap();
        assert_eq!(resulting_stack.len(), 2);
        assert_eq!(resulting_stack.get(0).unwrap(), &2);
        assert_eq!(resulting_stack.get(1).unwrap(), &82);
    }
    #[test]
    fn test_div_fail(){
        let instructions:Vec<i32> = vec![definitions::PUSH, 4,definitions::DIV,definitions::END];
        let resulting_error = cpu::system::compile(instructions).unwrap_err();
        assert_eq!(resulting_error, "Not enough arguments in the stack, for the command DIV in line 3".to_string());
    }
    
    #[test]
    fn test_pop(){
        let instructions:Vec<i32> = vec![definitions::PUSH, 7,definitions::PUSH, 12, definitions::POP,definitions::END];
        let resulting_stack = cpu::system::compile(instructions).unwrap();
        assert_eq!(resulting_stack.len(), 1);
        assert_eq!(resulting_stack.get(0).unwrap(), &7);
    }
     #[test]
    fn test_dup(){
        let instructions:Vec<i32> = vec![definitions::PUSH, 7,definitions::PUSH, 12, definitions::DUP,definitions::END];
        let resulting_stack = cpu::system::compile(instructions).unwrap();
        assert_eq!(resulting_stack.len(), 3);
        assert_eq!(resulting_stack.get(0).unwrap(), &12);
        assert_eq!(resulting_stack.get(1).unwrap(), &12);
        assert_eq!(resulting_stack.get(2).unwrap(), &7);
    }
     
     #[test]
    fn test_not(){
        let instructions:Vec<i32> = vec![definitions::PUSH, 1, definitions::NOT,definitions::END];
        let resulting_stack = cpu::system::compile(instructions).unwrap();
        assert_eq!(resulting_stack.len(), 1);
        assert_eq!(resulting_stack.get(0).unwrap(), &0);
    }
     
     #[test]
    fn test_and(){
        let mut instructions:Vec<i32> = vec![definitions::PUSH, 1,definitions::PUSH, 1, definitions::AND, definitions::END];
        let mut resulting_stack = cpu::system::compile(instructions).unwrap();
        assert_eq!(resulting_stack.len(), 1);
        assert_eq!(resulting_stack.get(0).unwrap(), &1);

        instructions = vec![definitions::PUSH, 0,definitions::PUSH, 0, definitions::AND, definitions::END];
        resulting_stack = cpu::system::compile(instructions).unwrap();
        assert_eq!(resulting_stack.len(), 1);
        assert_eq!(resulting_stack.get(0).unwrap(), &0);

        instructions = vec![definitions::PUSH, 1,definitions::PUSH, 0, definitions::AND, definitions::END];
        resulting_stack = cpu::system::compile(instructions).unwrap();
        assert_eq!(resulting_stack.len(), 1);
        assert_eq!(resulting_stack.get(0).unwrap(), &0);
    }
     
     #[test]
    fn test_or(){
        let mut instructions:Vec<i32> = vec![definitions::PUSH, 1,definitions::PUSH, 1, definitions::OR, definitions::END];
        let mut resulting_stack = cpu::system::compile(instructions).unwrap();
        assert_eq!(resulting_stack.len(), 1);
        assert_eq!(resulting_stack.get(0).unwrap(), &1);

        instructions = vec![definitions::PUSH, 0,definitions::PUSH, 0, definitions::OR, definitions::END];
        resulting_stack = cpu::system::compile(instructions).unwrap();
        assert_eq!(resulting_stack.len(), 1);
        assert_eq!(resulting_stack.get(0).unwrap(), &0);

        instructions = vec![definitions::PUSH, 1,definitions::PUSH, 0, definitions::OR, definitions::END];
        resulting_stack = cpu::system::compile(instructions).unwrap();
        assert_eq!(resulting_stack.len(), 1);
        assert_eq!(resulting_stack.get(0).unwrap(), &1);
    }
     
     #[test]
    fn test_iseq(){
        let mut instructions:Vec<i32> = vec![definitions::PUSH, 1,definitions::PUSH, 1, definitions::ISEQ, definitions::END];
        let mut resulting_stack = cpu::system::compile(instructions).unwrap();
        assert_eq!(resulting_stack.len(), 1);
        assert_eq!(resulting_stack.get(0).unwrap(), &1);

        instructions = vec![definitions::PUSH, 0,definitions::PUSH, 0, definitions::ISEQ, definitions::END];
        resulting_stack = cpu::system::compile(instructions).unwrap();
        assert_eq!(resulting_stack.len(), 1);
        assert_eq!(resulting_stack.get(0).unwrap(), &1);

        instructions = vec![definitions::PUSH, 1,definitions::PUSH, 0, definitions::ISEQ, definitions::END];
        resulting_stack = cpu::system::compile(instructions).unwrap();
        assert_eq!(resulting_stack.len(), 1);
        assert_eq!(resulting_stack.get(0).unwrap(), &0);
    }
     
     #[test]
    fn test_isgt(){
        let mut instructions:Vec<i32> = vec![definitions::PUSH, 18,definitions::PUSH, 18, definitions::ISGT, definitions::END];
        let mut resulting_stack = cpu::system::compile(instructions).unwrap();
        assert_eq!(resulting_stack.len(), 1);
        assert_eq!(resulting_stack.get(0).unwrap(), &0);

        instructions = vec![definitions::PUSH, 8,definitions::PUSH, 22, definitions::ISGT, definitions::END];
        resulting_stack = cpu::system::compile(instructions).unwrap();
        assert_eq!(resulting_stack.len(), 1);
        assert_eq!(resulting_stack.get(0).unwrap(), &1);

        instructions = vec![definitions::PUSH, 18,definitions::PUSH, 12, definitions::ISGT, definitions::END];
        resulting_stack = cpu::system::compile(instructions).unwrap();
        assert_eq!(resulting_stack.len(), 1);
        assert_eq!(resulting_stack.get(0).unwrap(), &0);
    }
     
     #[test]
    fn test_isge(){
        let mut instructions:Vec<i32> = vec![definitions::PUSH, 18,definitions::PUSH, 18, definitions::ISGE, definitions::END];
        let mut resulting_stack = cpu::system::compile(instructions).unwrap();
        assert_eq!(resulting_stack.len(), 1);
        assert_eq!(resulting_stack.get(0).unwrap(), &1);

        instructions = vec![definitions::PUSH, 8,definitions::PUSH, 22, definitions::ISGE, definitions::END];
        resulting_stack = cpu::system::compile(instructions).unwrap();
        assert_eq!(resulting_stack.len(), 1);
        assert_eq!(resulting_stack.get(0).unwrap(), &1);

        instructions = vec![definitions::PUSH, 18,definitions::PUSH, 12, definitions::ISGE, definitions::END];
        resulting_stack = cpu::system::compile(instructions).unwrap();
        assert_eq!(resulting_stack.len(), 1);
        assert_eq!(resulting_stack.get(0).unwrap(), &0);
    }
     
     #[test]
    fn test_jmp(){
        let mut instructions:Vec<i32> = vec![definitions::JMP, 4,definitions::PUSH, 18,  definitions::END];
        let mut resulting_stack = cpu::system::compile(instructions).unwrap();
        assert_eq!(resulting_stack.len(), 0);

        instructions = vec![definitions::JMP, 4,definitions::PUSH, 8, definitions::PUSH, 22,  definitions::END];
        resulting_stack = cpu::system::compile(instructions).unwrap();
        assert_eq!(resulting_stack.len(), 1);
        assert_eq!(resulting_stack.get(0).unwrap(), &22);

        instructions = vec![definitions::PUSH, 18, definitions::JMP, 6, definitions::PUSH, 12, definitions::PUSH, 32, definitions::END];
        resulting_stack = cpu::system::compile(instructions).unwrap();
        assert_eq!(resulting_stack.len(), 2);
        assert_eq!(resulting_stack.get(0).unwrap(), &32);
        assert_eq!(resulting_stack.get(1).unwrap(), &18);
    }
     
     #[test]
    fn test_jif(){
        let mut instructions:Vec<i32> = vec![definitions::PUSH, 1, definitions::JIF, 6, definitions::PUSH, 1, definitions::END];
        let mut resulting_stack = cpu::system::compile(instructions).unwrap();
        assert_eq!(resulting_stack.len(), 0);

        instructions = vec![definitions::JIF, 4,definitions::PUSH, 8, definitions::PUSH, 22,  definitions::END];
        let resulting_error = cpu::system::compile(instructions).unwrap_err();
        assert_eq!(resulting_error, "Not enough arguments in the stack, for the command JIF in line 1".to_string());

        instructions = vec![definitions::PUSH, 18, definitions::JIF, 6, definitions::PUSH, 12, definitions::PUSH, 32, definitions::END];
        resulting_stack = cpu::system::compile(instructions).unwrap();
        assert_eq!(resulting_stack.len(), 1);
        assert_eq!(resulting_stack.get(0).unwrap(), &32);
    }
     
     #[test]
    fn test_store_load(){
        let mut instructions:Vec<i32> = vec![definitions::PUSH, 144, definitions::STORE, 0, definitions::LOAD, 0, definitions::END];
        let resulting_stack = cpu::system::compile(instructions).unwrap();
        assert_eq!(resulting_stack.len(), 1);
        assert_eq!(resulting_stack.get(0).unwrap(), &144);

        instructions = vec![definitions::PUSH, 8, definitions::STORE];
        let resulting_error = cpu::system::compile(instructions).unwrap_err();
        assert_eq!(resulting_error, "Not enough arguments in the stack, for the command STORE.".to_string());
        
        instructions = vec![definitions::PUSH, 8, definitions::LOAD];
        let resulting_error = cpu::system::compile(instructions).unwrap_err();
        assert_eq!(resulting_error, "Not enough arguments in the stack, for the command LOAD.".to_string());
        
       
    }
}
