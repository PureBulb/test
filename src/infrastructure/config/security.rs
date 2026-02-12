use serde::{Deserialize, Serialize};

#[derive(Deserialize,Serialize,Debug,Clone)]
pub struct SecurityConfig {
    password_encoder: String,
    update_interval_sec:usize,
    exp_time:usize

}

impl SecurityConfig {
    pub fn password_encoder(&self) -> &str {
        &self.password_encoder
    }
    pub fn update_interval_sec(&self) ->&usize{
        &self.update_interval_sec
    }
    pub fn exp_time(&self) ->&usize{
        &*&self.exp_time
    }
}