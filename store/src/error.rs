use thiserror::Error;


#[derive(Error, Debug)]
 #[non_exhaustive] // tells other's code outside of crate about that more varient can be added later
pub enum ShadowError {
    #[error("key must not be empty")]
    EmptyKey,
    
} 


 pub type Result<T> = std::result::Result<T, ShadowError>;