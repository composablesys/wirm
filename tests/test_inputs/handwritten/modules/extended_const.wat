(module
  (global $base i32 (i32.const 100))
  (global i32 (i32.add (i32.const 1) (i32.const 2)))
  (global i32 (i32.sub (i32.const 10) (i32.const 3)))
  (global i32 (i32.mul (i32.const 4) (i32.const 5)))
  (global i64 (i64.add (i64.const 1) (i64.const 2)))
  (global i64 (i64.mul (i64.const 6) (i64.const 7)))
  ;; mix global.get with extended-const arithmetic
  (global i32 (i32.add (global.get $base) (i32.const 1)))
)
