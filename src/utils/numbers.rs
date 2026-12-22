#[macro_export]
macro_rules! find_number {
    ($func_name: ident, $number_type: ty, $comparison_op: tt) => {
        pub const fn $func_name(values: &[$number_type]) -> $number_type {
          if values.len() == 0 {
            return 0;
          }
          
          let mut value = values[0];

          for i in 1..values.len() {
            let  v = values[i];

            if v $comparison_op value {
              value = v;
            }
          }

          value
        }
    };
}

// find_number!()