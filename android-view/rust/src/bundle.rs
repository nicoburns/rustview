use jni::objects::JObject;

use crate::util::impl_reference;

#[repr(transparent)]
pub struct Bundle<'local>(pub JObject<'local>);

impl_reference!(Bundle, "android.os.Bundle");
