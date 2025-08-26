#![deny(clippy::all)]

use napi::bindgen_prelude::BigInt;
use napi_derive::napi;

use crate::types::space::{Grid, GridType, Space};

pub mod types;

#[napi]
pub fn plus_100(input: u32) -> u32 {
  input + 100
}

#[napi]
pub fn plus_200(input: u32) -> u32 {
  input + 200
}

#[allow(non_snake_case)]
#[napi]
pub fn getSpace(id: BigInt) -> Space {
  println!("getSpace: id={:?}", id);

  println!("getSpace: id.get_i64()={:?}", id.get_i64());

  let space = Space {
    id: id.get_i64().0.into(),
    r#type: "test".to_string(),
    name: "Test Space".to_string(),
    description: "This is a test space".to_string(),
  };

  println!("space={:?}", space);

  space
}

#[allow(non_snake_case)]
#[napi]
pub fn printGrid(grid: Grid) -> BigInt {
  println!(
    "Grid JSON: {}",
    serde_json::to_string_pretty(&grid).unwrap()
  );

  grid.id.0.into()
}

#[allow(non_snake_case)]
#[napi]
pub fn getSpace2(id: BigInt) -> Space {
  println!("getSpace2: id={:?}", id);

  let space = Space {
    id: id.into(),
    r#type: "test".to_string(),
    name: "Test Space".to_string(),
    description: "This is a test space".to_string(),
  };

  println!("space2={:?}", space);

  space
}

#[allow(non_snake_case)]
#[napi]
pub fn printSpace(space: Space) -> BigInt {
  println!("Space ID: {}", space.id);
  println!("Space Type: {}", space.r#type);
  println!("Space Name: {}", space.name);
  println!("Space Description: {}", space.description);

  space.id.0.into()
}

#[allow(non_snake_case)]
#[napi]
pub fn getGrid(id: BigInt) -> Result<Grid, napi::Error> {
  println!("getGrid: id={:?}", id);

  let space = Space {
    id: id.get_i64().0.into(),
    r#type: "test".to_string(),
    name: "Test Space".to_string(),
    description: "This is a test space".to_string(),
  };

  let grid = Grid {
    id: id.into(),
    r#type: GridType::Grid1,
    id2: 1234567890,
    space: space.clone(),
    spaces: vec![space],
    name: "Test Grid".to_string(),
    description: "This is a test grid".to_string(),
  };

  println!("grid={:?}", grid);

  Ok(grid)
}
