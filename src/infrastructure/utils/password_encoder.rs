use std::collections::HashMap;

use crate::infrastructure::config::SecurityConfig;
const SALT: &str = "Geek_Is_Number_One";

/// 密码编码器特征
pub trait PasswordEncoder: Send + Sync {
    /// 获取编码器标识
    fn id(&self) -> &str;
    
    /// 编码密码
    fn encode(&self, raw_password: &str) -> String;
    
    /// 验证密码
    fn verify(&self, raw_password: &str, encoded_password: &str) -> bool;
}

/// SHA256 密码编码器
pub struct Sha256PasswordEncoder;

impl PasswordEncoder for Sha256PasswordEncoder {
    fn id(&self) -> &str {
        "sha256"
    }

    fn encode(&self, raw_password: &str) -> String {
        use sha2::{Sha256, Digest};
        format!("{{sha256}}{:x}", Sha256::digest((raw_password.to_string() + SALT).as_bytes()))
    }

    fn verify(&self, raw_password: &str, encoded_password: &str) -> bool {
        self.encode(raw_password) == encoded_password
    }
}

/// BCRYPT 密码编码器
pub struct BcryptPasswordEncoder;

impl PasswordEncoder for BcryptPasswordEncoder {
    fn id(&self) -> &str {
        "bcrypt"
    }

    fn encode(&self, raw_password: &str) -> String {
        // 实现 bcrypt 编码逻辑
        use bcrypt::{hash, DEFAULT_COST};
        format!("{{bcrypt}}{}", hash(raw_password, DEFAULT_COST).unwrap()) // 示例实现
    }

    fn verify(&self, raw_password: &str, encoded_password: &str) -> bool {
        // 实现 bcrypt 验证逻辑
        use bcrypt::{verify};
        let encoded = &encoded_password[8..]; // 去掉 "{bcrypt}" 前缀
        verify(raw_password, encoded).unwrap_or(false)
    }
}

/// 密码编码器工厂 - 类似 Spring Security 的 PasswordEncoderFactory
pub struct PasswordEncoderFactory {
    encoders: HashMap<String, Box<dyn PasswordEncoder>>,
    default_encoder_id: String,
}

impl PasswordEncoderFactory {
    /// 创建工厂实例
    pub fn new(config:&SecurityConfig) -> Self {
        let mut encoders: HashMap<String, Box<dyn PasswordEncoder>> = HashMap::new();
        
        // 注册默认编码器
        let sha256 = Sha256PasswordEncoder;
        encoders.insert(sha256.id().to_string(), Box::new(sha256) as Box<dyn PasswordEncoder>);
        
        let bcrypt = BcryptPasswordEncoder;
        encoders.insert(bcrypt.id().to_string(), Box::new(bcrypt) as Box<dyn PasswordEncoder>);
        
        PasswordEncoderFactory {
            encoders,
            default_encoder_id: config.password_encoder().to_string(),
        }
    }

    /// 注册编码器
    pub fn register_encoder(&mut self, encoder: Box<dyn PasswordEncoder>) {
        self.encoders.insert(encoder.id().to_string(), encoder);
    }

    /// 设置默认编码器
    pub fn set_default_encoder(&mut self, encoder_id: &str) {
        if self.encoders.contains_key(encoder_id) {
            self.default_encoder_id = encoder_id.to_string();
        }
    }

    /// 获取编码器
    fn get_encoder(&self, encoder_id: &str) -> Option<&Box<dyn PasswordEncoder>> {
        self.encoders.get(encoder_id)
    }

    /// 从编码密码中提取编码器ID
    fn extract_encoder_id(encoded_password: &str) -> Option<String> {
        if encoded_password.starts_with('{') {
            if let Some(end_pos) = encoded_password.find('}') {
                return Some(encoded_password[1..end_pos].to_string());
            }
        }
        None
    }
}

// impl Default for PasswordEncoderFactory {
//     fn default() -> Self {
//         Self::new()
//     }
// }

/// 委托密码编码器 - 类似 Spring Security 的 DelegatingPasswordEncoder
pub struct DelegatingPasswordEncoder {
    factory: PasswordEncoderFactory,
}

impl DelegatingPasswordEncoder {
    /// 创建委托编码器
    pub fn new(config:&SecurityConfig) -> Self {
        DelegatingPasswordEncoder {
            factory: PasswordEncoderFactory::new(config),
        }
    }

    /// 使用指定的工厂创建
    pub fn with_factory(factory: PasswordEncoderFactory) -> Self {
        DelegatingPasswordEncoder { factory }
    }

    /// 获取可变的工厂引用
    pub fn factory_mut(&mut self) -> &mut PasswordEncoderFactory {
        &mut self.factory
    }

    /// 编码密码 - 使用默认编码器
    pub fn encode(&self, raw_password: &str) -> String {
        if let Some(encoder) = self.factory.get_encoder(&self.factory.default_encoder_id) {
            encoder.encode(raw_password)
        } else {
            // 回退到 SHA256
            Sha256PasswordEncoder.encode(raw_password)
        }
    }

    /// 验证密码 - 根据编码密码中的标识自动选择编码器
    pub fn verify(&self, raw_password: &str, encoded_password: &str) -> bool {
        if let Some(encoder_id) = PasswordEncoderFactory::extract_encoder_id(encoded_password) {
            if let Some(encoder) = self.factory.get_encoder(&encoder_id) {
                return encoder.verify(raw_password, encoded_password);
            }
        }
        false
    }

    /// 检查密码是否需要更新 - 类似 Spring Security 的 upgradeEncoding
    pub fn needs_upgrade(&self, encoded_password: &str) -> bool {
        if let Some(encoder_id) = PasswordEncoderFactory::extract_encoder_id(encoded_password) {
            encoder_id != self.factory.default_encoder_id
        } else {
            true
        }
    }

    /// 升级密码编码 - 如果使用的编码器已过时，则重新编码
    pub fn upgrade_password(&self, raw_password: &str, encoded_password: &str) -> Option<String> {
        if self.verify(raw_password, encoded_password) && self.needs_upgrade(encoded_password) {
            Some(self.encode(raw_password))
        } else {
            None
        }
    }
}

// impl Default for DelegatingPasswordEncoder {
//     fn default() -> Self {
//         Self::new()
//     }
// }