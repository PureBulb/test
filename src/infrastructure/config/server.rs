use serde::{Deserialize, Serialize};
#[derive(Deserialize,Serialize,Debug,Clone)]
pub struct Server{
    host: String,
    port: u16,
    workid: i32,
    datacenterid: i32,
}

impl Server{
    pub fn address(&self) -> String{
        format!("{}:{}", self.host, self.port)
    }
    pub fn host(&self) -> String{
        self.host.clone()
    }
    pub fn port(&self) -> u16{
        self.port
    }
    pub fn workid(&self) -> i32{
        self.workid
    }
    pub fn datacenterid(&self) -> i32{
        self.datacenterid
    }
}