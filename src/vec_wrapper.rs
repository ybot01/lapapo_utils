use crate::global_error::{GlobalError, GlobalResult};

#[derive(Debug, Clone)]
pub struct VecWrapper{
    bytes: Vec<u8>,
    index: usize
}

impl<T: Into<Vec<u8>>> From<T> for VecWrapper{
    fn from(bytes: T) -> Self {
        Self {
            bytes: bytes.into(),
            index: 0
        }
    }
}

macro_rules! impl_read_be {
    ($($fn_name:ident : $ty:ty),* $(,)?) => {
        $(
            pub fn $fn_name(&mut self) -> GlobalResult<$ty> {
                self.read_bytes_fixed().map(<$ty>::from_be_bytes)
            }
        )*
    };
}

impl VecWrapper{

    pub fn read_bool(&mut self) -> GlobalResult<bool>{
        self.read_u8().map(|x| x != 0)
    }

    pub fn read_u8(&mut self) -> GlobalResult<u8> {
        let byte = *self.bytes.get(self.index).ok_or(GlobalError::RETURNED_NONE)?;
        self.index += 1;
        Ok(byte)
    }

    impl_read_be! {
        read_u16: u16,
        read_u32: u32,
        read_u64: u64,
        read_u128: u128,
        read_usize: usize
    }

    fn read_bytes(&mut self, length: usize) -> GlobalResult<&[u8]>{
        let read_bytes = self.bytes.get(self.index..(self.index+length))
            .ok_or(GlobalError::Const("tried to read beyond end of vecwrapper"))?;
        self.index += length;
        Ok(read_bytes)
    }

    pub fn read_vec(&mut self, length: usize) -> GlobalResult<Vec<u8>>{
        Ok(self.read_bytes(length)?.to_vec())
    }

    pub fn read_bytes_fixed<const N: usize>(&mut self) -> GlobalResult<[u8;N]>{
        Ok(self.read_bytes(N)?.try_into()?)
    }

    pub fn read_vecwrapper(&mut self, length: usize) -> GlobalResult<Self>{
        Ok(Self::from(self.read_vec(length)?))
    }

    pub fn read_vecwrapper_fixed<const N: usize>(&mut self) -> GlobalResult<Self>{
        self.read_vecwrapper(N)
    }

    pub fn get_inner_vec(self) -> Vec<u8>{
        self.bytes
    }

    pub const fn length_remaining(&self) -> usize{
        self.bytes.len() - self.index
    }
    
    pub fn read_bytes_to_end(&mut self) -> GlobalResult<Vec<u8>>{
        self.read_vec(self.length_remaining())
    }

    pub const fn length(&self) -> usize {self.bytes.len()}
}