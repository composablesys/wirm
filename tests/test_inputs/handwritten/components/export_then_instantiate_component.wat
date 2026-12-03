(component
  ;; component 0
  (component (;0;)
    (core module (;0;)
      (func (;0;) (result i32)
        i32.const 1
      )
      (export "run" (func 0))
    )
    (core instance (;0;) (instantiate 0))
    (func (;0;) (canon lift (core func 0 "run")))
    (export "run" (func 0))
  )
  ;; export component 0 -> occupies the COMPONENT index space
  (export "exported" (component 0))
  ;; component 1 (references component index space for its own nested def)
  (component (;2;)
    (core module (;0;)
      (func (;0;) (result i32)
        i32.const 2
      )
      (export "run" (func 0))
    )
    (core instance (;0;) (instantiate 0))
    (func (;0;) (canon lift (core func 0 "run")))
    (export "run" (func 0))
  )
  ;; instantiate a component by index after the export
  (instance (;0;) (instantiate 2))
)
