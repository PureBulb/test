use axum::{Extension, Router};
use axum::{Json,extract::State};
use axum_extra::extract::CookieJar;

use crate::application::exception::errorcode::ErrCode;
use crate::application::vo::response_vo::Response;
use crate::infrastructure::context::AppState;
use crate::application::vo::user_vo::LoginUserVo;

pub async fn register(State(app_state): State<AppState>,Json(mut data):Json<LoginUserVo>) -> Result<Json<Response<&'static str>>,ErrCode> {
let res = service::user::register(&app_state,&mut data).await?;
match res {
    Ok(_) => Json(Response{
        code:200,
        message:"success".to_string(),
        data:Some("register success")
    }),
    Err(e) => Json(Response{
        code:500,
        message:e,
        data:None
    })
}
}

pub async fn login(
State(app_state): State<AppState>,
cookiejar: CookieJar,
Json(data): Json<User>,
) -> (CookieJar, Json<Response<String>>) {

match service::user::login(
    &app_state,
    &data.username,
    &data.password,
    cookiejar.clone(),
).await {
    Ok((jar, token)) => (
        jar,
        Json(Response {
            code: 200,
            message: "success".to_string(),
            data: Some(token),
        })
    ),
    Err(e) => (
        cookiejar,
        Json(Response {
            code: 500,
            message: e,
            data: None,
        })
    ),
}
}

pub async fn test(State(app_state): State<AppState>,user:AuthUser) ->Json<Response<User>>{

Json(Response{
    code:200,
    message:"success".to_string(),
    data:None
})
}
pub async fn refresh(State(app_state):State<AppState>,cookiejar:CookieJar)->(CookieJar,Json<Response<String>>){
match refresh_token(&app_state, cookiejar.clone()).await{
    Ok((jar,token)) => (
        jar,
        Json(Response{
            code:200,
            message:"success".to_string(),
            data:Some(token)
        })),
    Err(e) => (cookiejar,Json(Response{
        code:500,
        message:e,
        data:None
    }))
}

}




pub  fn router() -> Router<AppState>{
        Router::new()
        .route("/user/register", post(register))
        .route("/user/login", post(login))
        .route("/user/test", get(test))
        .route("/auth/refresh", get(refresh))
        .layer(Extension(TestExtention))
}