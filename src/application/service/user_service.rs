use crate::{application::vo::user_vo::LoginUserVo, infrastructure::context::AppState};


use crate::application::exception::errorcode::ErrCode;
pub  async fn register(state:AppState,data:LoginUserVo)->Result<(),ErrCode>{

}
pub async  fn login()->Result<(),ErrCode>{}
