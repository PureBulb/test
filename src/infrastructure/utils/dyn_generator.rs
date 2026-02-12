use std::{sync::Mutex, time::SystemTime};

use sha2::{Sha256, Digest};

use crate::infrastructure::config::SecurityConfig;
use once_cell::sync::Lazy;

pub static DYN_GENERATOR:Lazy<Mutex<DynGenerator>> = Lazy::new(||{
    Mutex::new(
        DynGenerator::new()
    )
});
pub struct DynGenerator{
    rand_num:i64,
    old_num:Option<i64>,
    timer:SystemTime,
    update_interval:usize,
    exp_time:usize,
}

impl DynGenerator{
    fn new()->Self{
        DynGenerator{
            rand_num:rand::random::<i64>(),
            old_num:None,
            timer:SystemTime::now(),
            update_interval:36000,
            exp_time: 0,
        }
    }
    pub fn set_config(&mut self,config:&SecurityConfig){
        self.timer = SystemTime::now();
        self.update_interval = *config.update_interval_sec();
        self.exp_time = *config.exp_time();
    }
    pub fn get_dyn_num(&mut self)->i64{
        match self.timer.elapsed(){
            Ok(e) => {
                if e.as_secs()>self.update_interval as u64{
                    self.timer = SystemTime::now();
                    self.old_num = Some(self.rand_num);
                    self.rand_num =rand::random::<i64>();
                }
                self.rand_num
            },
            Err(_) => self.rand_num,
        }

    }
    pub fn get_dyn_token(&mut self)->String{
        let num = self.get_dyn_num();
        format!("{:x}", Sha256::digest(format!("{}",num).as_bytes()))
    }
    pub fn get_dyn_old_num(&mut self)->Option<i64>{
        match self.timer.elapsed(){
            Ok(e) => {
                if e.as_secs()>*self.exp_time() as u64{
                    self.old_num = None;
                }
                self.old_num
            },
            Err(_) => None,
        }
    }
    pub fn get_dyn_old_token(&mut self)->Option<String>{
        let num = match self.get_dyn_old_num() {
            Some(n) => n,
            None => {return None;}
        };

        Some(format!("{:x}", Sha256::digest(format!("{}",num).as_bytes())))
    }
    pub fn exp_time(&self)->&usize{
        &self.exp_time
    }
}