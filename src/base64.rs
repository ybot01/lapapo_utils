use base64::Engine;
use base64::prelude::{BASE64_STANDARD, BASE64_URL_SAFE_NO_PAD};
use serde::{Deserialize, Deserializer, Serializer};
use serde::de::Error;
use crate::global_error::GlobalResult;

pub fn base64_encode(bytes: impl AsRef<[u8]>) -> String {
    BASE64_STANDARD.encode(bytes)
}

pub fn base64_decode(string: impl AsRef<[u8]>) -> GlobalResult<Vec<u8>>{
    Ok(BASE64_STANDARD.decode(string)?)
}

pub fn base64_decode_fixed<const N: usize>(string: impl AsRef<[u8]>) -> GlobalResult<[u8; N]>{
    Ok(base64_decode(string)?.as_slice().try_into()?)
}

pub fn base64_encode_url_safe(bytes: impl AsRef<[u8]>) -> String{
    BASE64_URL_SAFE_NO_PAD.encode(bytes)
}

pub fn base64_decode_url_safe(string: impl AsRef<[u8]>) -> GlobalResult<Vec<u8>>{
    Ok(BASE64_URL_SAFE_NO_PAD.decode(string)?)
}

pub fn base64_decode_url_safe_fixed<const N: usize>(string: impl AsRef<[u8]>) -> GlobalResult<[u8; N]>{
    Ok(base64_decode_url_safe(string)?.as_slice().try_into()?)
}

pub fn serialise_bytes_to_base64<T: AsRef<[u8]>, S: Serializer>(array: &T, serializer: S) -> Result<S::Ok, S::Error>{
    serializer.serialize_str(&base64_encode(array))
}

pub fn deserialise_base64_to_fixed_bytes<'de, D: Deserializer<'de>, const N: usize>(deserializer: D) -> Result<[u8;N], D::Error>{
    base64_decode_fixed(String::deserialize(deserializer)?).map_err(|err| Error::custom(err.to_string()))
}

pub fn deserialise_base64_to_bytes<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Vec<u8>, D::Error>{
    base64_decode(String::deserialize(deserializer)?).map_err(|err| Error::custom(err.to_string()))
}

