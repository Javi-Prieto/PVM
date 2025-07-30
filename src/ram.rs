pub mod system{
    use std::collections::HashMap;
    #[derive(Debug, Clone)]
    pub struct RAMMEM{
        memory: HashMap<i32, i32>,
    }

    pub const UNSUPPORTED_INDEX_ERROR: &str = "The RAM does only support 255 positive indexes";
    impl RAMMEM {
        
        pub fn new()-> RAMMEM{
            RAMMEM { memory: HashMap::new() }
        }
         
        pub fn get_or_default(&self, index: i32) -> Result<i32, &'static str>{
            if 0 >= index && index > 0xFF {
                return Err(UNSUPPORTED_INDEX_ERROR);
            }
            match self.memory.get(&index){
                None => return Ok(0),
                Some(value) => return Ok(*value)
            }
        }

        pub fn push(&mut self, index: i32, value: i32) -> Result<(), &'static str>{
            if  0 >= index && index > 0xFF {
                return Err(UNSUPPORTED_INDEX_ERROR);
            }
            self.memory.insert(index, value);
            return Ok(());
        }
    }
}

#[cfg(test)]
mod ram_tests{
    use crate::ram::system::{RAMMEM, UNSUPPORTED_INDEX_ERROR};

   #[test]
   fn test_push_and_get_or_default() {
        let mut mem = RAMMEM::new();
        let push_res = mem.push(18, 32).unwrap();
        let push_err = mem.push(300, 400).unwrap_err();
        let res1 = mem.get_or_default(18).unwrap();
        let res2 = mem.get_or_default(0).unwrap();
        let err1 = mem.get_or_default(596).unwrap_err();

        assert_eq!(res1, 32);
        assert_eq!(res2, 0);
        assert_eq!(err1, UNSUPPORTED_INDEX_ERROR);
        assert_eq!(push_err, UNSUPPORTED_INDEX_ERROR);
        assert_eq!(push_res, ());
   } 
}
