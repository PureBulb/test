
pub struct PermissionDto{
    id:i64,
    permission:String,
    source:String
}
pub struct RoleDto{
    role_id:i64,
    role:String,
    permission:Vec<PermissionDto>
}
pub struct UserDto{
    user_id:i64,
    username:String,
    password:String,
    role:Vec<RoleDto>
}

