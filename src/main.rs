use intel_mkl_src::*;

unsafe extern "C" {
  fn cblas_ddot(n: i32, x: *const f64, incx: i32, y: *const f64, incy: i32) -> f64;
}

fn main() {
  let x = [1.0, 2.0, 3.0];
  let y = [4.0, 5.0, 6.0];

  unsafe {
    let dot = cblas_ddot(
      x.len() as i32,
      x.as_ptr(),
      1, // stride
      y.as_ptr(),
      1,
    );
    println!("dot = {}", dot); // should print 32.0
  }
}
