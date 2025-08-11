pub mod file_interpreter {
    use std::{fs::File, io::Read};

    use crate::definitions::{END, PUSH, POP, DUP, ADD, SUB, MUL, DIV, NOT, AND, OR, ISEQ, ISGT, ISGE, JMP, JIF, LOAD, STORE};

    pub fn interprete_file(file_name: String)-> Result<Vec<i32>, String>{
        if !file_name.ends_with(".pasm") {return Err("Not recognizable file extension".to_string());}
        let mut file = match File::open(file_name){
            Ok(file) => file,
            Err(err) => return Err(err.to_string())
        };
        let mut file_string: String = String::new();
        match file.read_to_string(&mut file_string){
            Ok(_) => {},
            Err(err) => return Err(err.to_string())
        };
        let mut resulting_vector = Vec::new();
        let mut line_to_opcode_index: Vec<usize> = Vec::new();
        let mut current_opcode: usize = 0;
        for (index, line) in file_string.lines().enumerate() {
            let line = line.trim();
            if line.is_empty(){
                continue;
            }
            let line_parts: Vec<&str> = line.split_whitespace().collect();
            if line_parts.is_empty(){
                return Err("Empty instruction at line ".to_string() + &(index+1).to_string())
            }
            line_to_opcode_index.push(current_opcode);
            match line_parts[0]{
                "PUSH" => {
                    resulting_vector.push(PUSH);
                    match line_parts[1].parse::<i32>() {
                        Ok(num) => {resulting_vector.push(num);},
                        Err(err) => return Err(err.to_string()+" | line "+ &(index+1).to_string())
                    };
                    current_opcode += 1;
                },
                "POP" => {resulting_vector.push(POP);},
                "DUP" => {resulting_vector.push(DUP);},
                "ADD" => {resulting_vector.push(ADD);},
                "SUB" => {resulting_vector.push(SUB);},
                "MUL" => {resulting_vector.push(MUL);},
                "DIV" => { resulting_vector.push(DIV);},
                "NOT" => {resulting_vector.push(NOT);},
                "AND" => {resulting_vector.push(AND);},
                "OR" => {resulting_vector.push(OR);},
                "ISEQ" => {resulting_vector.push(ISEQ);},
                "ISGE" => {resulting_vector.push(ISGE);},
                "ISGT" => {resulting_vector.push(ISGT);},
                "JMP" => {
                    resulting_vector.push(JMP);
                    match line_parts[1].parse::<i32>() {
                        Ok(num) => {resulting_vector.push(num);},
                        Err(err) => return Err(err.to_string()+" | line "+ &(index+1).to_string())
                    };
                    current_opcode += 1;
                },
                "JIF" => {
                    resulting_vector.push(JIF);
                    match line_parts[1].parse::<i32>() {
                        Ok(num) => {resulting_vector.push(num);},
                        Err(err) => return Err(err.to_string()+" | line "+ &(index+1).to_string())
                    };
                    current_opcode += 1;
                },
                "LOAD" => {
                    resulting_vector.push(LOAD);
                    match line_parts[1].parse::<i32>() {
                        Ok(num) => {resulting_vector.push(num);},
                        Err(err) => return Err(err.to_string()+" | line "+ &(index+1).to_string())
                    };
                    current_opcode += 1;
                },
                "STORE" => {
                    resulting_vector.push(STORE);
                    match line_parts[1].parse::<i32>() {
                        Ok(num) => {resulting_vector.push(num);},
                        Err(err) => return Err(err.to_string()+" | line "+ &(index+1).to_string())
                    };
                    current_opcode += 1;
                },
                "END" => {
                    resulting_vector.push(END);
                    break;
                },
                _ => {return Err("Unexpected instruction".to_string())}
            }
            current_opcode += 1;
        }
        
        if resulting_vector.last().unwrap_or(&0) != &END {
            return Err("End not reached.".to_string());
        }
        let mut index: usize = 0;
        while index < resulting_vector.len() {
            if resulting_vector[index] == JMP || resulting_vector[index] == JIF {
                let line_num = resulting_vector[index + 1] as usize;
                if line_num <= 0 || line_num > line_to_opcode_index.len() {
                    return Err(format!("Invalid jump target line {} at opcode index {}", line_num, index));
                }
                resulting_vector[index + 1] = line_to_opcode_index[line_num - 1] as i32;
                index += 1;
            }else if resulting_vector[index] == PUSH || resulting_vector[index] == STORE || resulting_vector[index] == LOAD {
                index += 1;
            } 
            index += 1;
        }

        return Ok(resulting_vector);
    }
}

#[cfg(test)]
mod file_interpreter_test{
    use crate::interpreter::{file_interpreter, test_helper};
    use crate::definitions::{DUP, END, POP, PUSH, STORE};
    
    #[test]
    fn test_interprete_file(){
        let vec_file = vec![PUSH, 32, STORE, 0, PUSH, 15, DUP, STORE, 1, POP];
        let mut vec_result = vec_file.clone();
        vec_result.push(END);
        let file_name= test_helper::create_file_from_instructions(vec_file).unwrap();
        let i_res = file_interpreter::interprete_file(file_name).unwrap();
        assert_eq!(vec_result, i_res);

    }
   
}
#[cfg(test)]
mod test_helper {
    use std::{fs::{self, File}, io::Write};

    use crate::definitions::{ADD, AND, DIV, DUP, END, ISEQ, ISGE, ISGT, JIF, JMP, LOAD, MUL, NOT, OR, POP, PUSH, STORE, SUB};

    pub fn create_file_from_instructions(instructions: Vec<i32>)-> Result<String, String>{
        const FILENAME: &str = "temp.pasm";
        let mut file = File::create(FILENAME).unwrap();
        let mut instructions_pointer: usize = 0;
        let mut result_string: String = String::new();
        let mut is_end: bool = false;
        while instructions_pointer < instructions.len() && !is_end{
            match instructions[instructions_pointer] {
                PUSH => {
                    instructions_pointer += 1;
                    result_string = format!("{result_string}PUSH {}\n", instructions[instructions_pointer]);
                },
                POP => {
                    result_string = format!("{result_string}POP\n");
                },
                DUP => {
                    result_string = format!("{result_string}DUP\n");
                },
                ADD => {
                    result_string = format!("{result_string}ADD\n");
                },
                SUB => {
                    result_string = format!("{result_string}SUB\n");
                },
                MUL => {
                    result_string = format!("{result_string}MUL\n");
                },
                DIV => {
                    result_string = format!("{result_string}DIV\n");
                },
                NOT => {
                    result_string = format!("{result_string}NOT\n");
                },
                AND => {
                    result_string = format!("{result_string}AND\n");
                },
                OR => {
                    result_string = format!("{result_string}OR\n");
                },
                ISEQ => {
                    result_string = format!("{result_string}ISEQ\n");
                },
                ISGT => {
                    result_string = format!("{result_string}ISGT\n");
                },
                ISGE => {
                    result_string = format!("{result_string}ISGE\n");
                },
                JMP => {
                    instructions_pointer += 1;
                    result_string = format!("{result_string}JMP {}\n", instructions[instructions_pointer]);
                },
                
                JIF => {
                    instructions_pointer += 1;
                    result_string = format!("{result_string}JIF {}\n", instructions[instructions_pointer]);
                },
                LOAD => {
                    instructions_pointer += 1;
                    result_string = format!("{result_string}LOAD {}\n", instructions[instructions_pointer]);
                },

                STORE => {
                    instructions_pointer += 1;
                    result_string = format!("{result_string}STORE {}\n", instructions[instructions_pointer]);
                },

                END => {
                    result_string = format!("{result_string}END");
                    is_end = true;
                },
                _ => {instructions_pointer +=1}
            }
            instructions_pointer += 1;
        }
        if !result_string.contains("END") {
            result_string = format!("{result_string}END");
        }
        match file.write_all(result_string.as_bytes()){
            Ok(_)=>return Ok(FILENAME.to_string()),
            Err(_)=> return Err("Error Writting file".to_string())
        };
    }

    fn delete_test_file(test_file_name: String)-> Result<(), ()>{
       return match fs::remove_file(test_file_name){
        Ok(()) => Ok(()),
        Err(_) => Err(()) 
       };
    }

    #[test]
    fn test_create_file(){
        const FILENAME: &str = "temp.pasm";
        let result = create_file_from_instructions(vec![PUSH, 32, STORE, 0, PUSH, 15, DUP, STORE, 1, POP]).unwrap();
        assert_eq!(result, FILENAME);
    }

    #[test]
    fn test_delete_file(){
        const FILENAME: &str = "temp.pasm";
        let result = delete_test_file(FILENAME.to_string()).unwrap();
        assert_eq!((), result);
    }
}
