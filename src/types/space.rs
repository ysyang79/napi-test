use std::{fmt, str::FromStr};

use napi::bindgen_prelude::BigInt;
use napi::{
  bindgen_prelude::{FromNapiValue, ToNapiValue},
  sys::{napi_env, napi_value},
};
use napi_derive::napi;

use serde::{Deserialize, Serialize};

#[derive(Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, PartialOrd, Ord, Hash)]
pub struct SpaceId(pub i64);

impl SpaceId {
  pub fn new(inner: i64) -> Self {
    Self(inner)
  }
}

impl napi::bindgen_prelude::TypeName for SpaceId {
  fn type_name() -> &'static str {
    println!("SpaceId:type_name");
    "bigint"
  }

  fn value_type() -> napi::ValueType {
    napi::ValueType::BigInt
  }
}

impl FromNapiValue for SpaceId {
  unsafe fn from_napi_value(env: napi_env, value: napi_value) -> napi::Result<Self> {
    println!("SpaceId:from_napi_value: {:?}", value);

    let id = unsafe { BigInt::from_napi_value(env, value) }?;
    println!("i64::MAX={}", i64::MAX);
    println!("SpaceId:from_napi_value: id={:?} i64::MAX={}", id, i64::MAX);
    Ok(SpaceId::new(id.get_i64().0))
  }
}

impl ToNapiValue for SpaceId {
  unsafe fn to_napi_value(env: napi_env, val: Self) -> napi::Result<napi_value> {
    let a = BigInt::from(val.0);

    let ret = unsafe { BigInt::to_napi_value(env, a) };

    println!("SpaceId:to_napi_value: val={:?} ret={:?}", val, ret);
    ret
  }
}

impl From<i64> for SpaceId {
  fn from(inner: i64) -> Self {
    Self::new(inner)
  }
}

impl From<BigInt> for SpaceId {
  fn from(inner: BigInt) -> Self {
    Self::new(inner.get_i64().0)
  }
}

impl From<SpaceId> for i64 {
  fn from(value: SpaceId) -> Self {
    value.0
  }
}

impl FromStr for SpaceId {
  type Err = std::num::ParseIntError;

  fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
    let inner = s.parse::<i64>()?;

    Ok(Self::new(inner))
  }
}

impl fmt::Display for SpaceId {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(f, "{}", self.0)
  }
}

impl fmt::Debug for SpaceId {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(f, "{}", self.0)
  }
}

#[napi(object, js_name = "NapiSpace")]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Space {
  #[napi(ts_type = "bigint")]
  pub id: SpaceId,

  pub r#type: String,

  pub name: String,
  pub description: String,
}

#[derive(Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, PartialOrd, Ord, Hash)]
pub struct GridId(pub i64);

impl GridId {
  pub fn new(inner: i64) -> Self {
    Self(inner)
  }
}

impl napi::bindgen_prelude::TypeName for GridId {
  fn type_name() -> &'static str {
    "bigint"
  }

  fn value_type() -> napi::ValueType {
    napi::ValueType::BigInt
  }
}

impl FromNapiValue for GridId {
  unsafe fn from_napi_value(env: napi_env, value: napi_value) -> napi::Result<Self> {
    let id = unsafe { BigInt::from_napi_value(env, value) }?;
    Ok(id.into())
  }
}

impl ToNapiValue for GridId {
  unsafe fn to_napi_value(env: napi_env, val: Self) -> napi::Result<napi_value> {
    unsafe { BigInt::to_napi_value(env, val.0.into()) }
  }
}

impl From<BigInt> for GridId {
  fn from(inner: BigInt) -> Self {
    Self::new(inner.get_i64().0)
  }
}

impl From<i64> for GridId {
  fn from(inner: i64) -> Self {
    Self::new(inner)
  }
}

impl From<GridId> for i64 {
  fn from(value: GridId) -> Self {
    value.0
  }
}

impl FromStr for GridId {
  type Err = std::num::ParseIntError;

  fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
    let inner = s.parse::<i64>()?;

    Ok(Self::new(inner))
  }
}

impl fmt::Display for GridId {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(f, "{}", self.0)
  }
}

impl fmt::Debug for GridId {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(f, "{}", self.0)
  }
}

#[napi(object, js_name = "NapiGrid")]
#[derive(Debug, Serialize, Deserialize)]
pub struct Grid {
  #[napi(ts_type = "bigint")]
  pub id: GridId,

  #[napi(ts_type = "string")]
  pub r#type: GridType,

  #[napi(ts_type = "bigint")]
  pub id2: i64,
  pub name: String,
  pub description: String,

  pub space: Space,

  pub spaces: Vec<Space>,
}

// #[napi(string_enum, js_name = "NapiGridType")]
// #[napi(js_name = "NapiGridType")]
#[derive(Debug, Serialize, Deserialize)]
pub enum GridType {
  Grid1,
  Grid2,
}

impl napi::bindgen_prelude::TypeName for GridType {
  fn type_name() -> &'static str {
    println!("GridType:type_name");
    "string"
  }

  fn value_type() -> napi::ValueType {
    napi::ValueType::String
  }
}

impl FromNapiValue for GridType {
  unsafe fn from_napi_value(env: napi_env, value: napi_value) -> napi::Result<Self> {
    let id = unsafe { String::from_napi_value(env, value) }?;

    Ok(if id == "Grid1" {
      GridType::Grid1
    } else {
      GridType::Grid2
    })
  }
}

impl ToNapiValue for GridType {
  unsafe fn to_napi_value(env: napi_env, val: Self) -> napi::Result<napi_value> {
    match val {
      GridType::Grid1 => unsafe { String::to_napi_value(env, "Grid1".to_string()) },
      GridType::Grid2 => unsafe { String::to_napi_value(env, "Grid2".to_string()) },
    }
  }
}
