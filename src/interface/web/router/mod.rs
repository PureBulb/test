use axum::{Router, extract::State};

use crate::infrastructure::context::AppState;
mod user;
trait RouterBuilder {
    fn build(&self)->Router;
}

const BUILDER_REGISTER:Vec<Box<dyn RouterBuilder>> = vec![];