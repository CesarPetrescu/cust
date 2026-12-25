use cust::interpret;

#[test]
fn direct_row_pointer_arrays_support_char_and_bool_storage() {
    let program = r#"
        int main(void) {
            char chars[2][2] = {{'a', 'b'}, {'c', 'd'}};
            _Bool flags[2][2] = {{1, 0}, {1, 1}};
            char (*char_rows[2])[2] = {chars, chars + 1};
            _Bool (*flag_rows[2])[2] = {flags, flags + 1};
            char_rows[1][0][1] = 'Z';
            flag_rows[0][0][1] = 1;
            if (chars[1][1] != 'Z' || flags[0][1] != 1) return 1;
            if (char_rows[0][1][0] != 'c' || flag_rows[1][0][0] != 1) return 2;
            return (char_rows[0][0][1] == 'b' && flag_rows[1][0][1] == 1) ? 0 : 3;
        }
    "#;

    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn typedef_row_pointer_arrays_support_char_and_bool_objects_and_fields() {
    let program = include_str!("fixtures/compat/valid/row_pointer_scalar_type_typedefs.c");

    assert_eq!(interpret(program), Ok(0));
}
