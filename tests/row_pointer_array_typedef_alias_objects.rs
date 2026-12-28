use cust::interpret;

#[test]
fn fixed_array_typedef_row_pointer_array_alias_supports_objects() {
    let program = r#"
        typedef int Row[2];
        typedef Row *Rows[2];
        int main(void) {
            int values[2][2] = {{1, 2}, {3, 4}};
            Rows rows = {values, values + 1};
            if (rows[1][0][1] != 4) return 1;
            if (sizeof(rows) != 2 * sizeof(rows[0])) return 2;
            int marker = 0;
            if (sizeof(rows[marker++][0][marker++]) != sizeof(int)) return 3;
            return marker == 0 ? 0 : 4;
        }
    "#;

    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn fixed_array_typedef_row_pointer_array_alias_covers_declaration_forms() {
    let program = r#"
        typedef int Row[2];
        typedef Row *Rows[2];
        typedef char CharRow[2];
        typedef CharRow *CharRows[1];
        Rows file_rows;
        int main(void) {
            int values[2][2] = {{1, 2}, {3, 4}};
            char chars[1][2] = {{5, 6}};
            Rows rows, other;
            rows[0] = values;
            other[1] = values + 1;
            file_rows[0] = values + 1;
            CharRows char_rows = {chars};
            if (rows[0][0][1] != 2) return 1;
            if (other[1][0][1] != 4) return 2;
            if (file_rows[0][0][1] != 4) return 3;
            return char_rows[0][0][1] == 6 ? 0 : 4;
        }
    "#;

    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn fixed_array_typedef_row_pointer_array_alias_preserves_const() {
    let const_slot = r#"
        typedef int Row[2];
        typedef Row * const Rows[1];
        int main(void) {
            int values[1][2] = {{2, 6}};
            Rows rows = {values};
            if (rows[0][0][1] != 6) return 1;
            rows[0] = values;
            return 0;
        }
    "#;
    assert!(
        interpret(const_slot)
            .unwrap_err()
            .to_string()
            .contains("const")
    );

    let const_pointee = r#"
        typedef const int Row[2];
        typedef Row *Rows[1];
        int main(void) {
            int values[1][2] = {{2, 6}};
            Rows rows = {values};
            if (rows[0][0][1] != 6) return 1;
            rows[0][0][0] = 9;
            return 0;
        }
    "#;
    assert_eq!(
        interpret(const_pointee).unwrap_err().to_string(),
        "cannot assign through pointer to const"
    );
}

#[test]
fn fixed_array_typedef_row_pointer_array_alias_supports_aggregate_fields() {
    let program = r#"
        typedef int Row[2];
        typedef Row *Rows[2];
        struct Holder { Rows rows; };
        int main(void) {
            int values[2][2] = {{1, 2}, {3, 4}};
            struct Holder holder = {.rows = {values, values + 1}};
            struct Holder *slot = &holder;
            if (holder.rows[1][0][1] != 4) return 1;
            slot->rows[0] = values + 1;
            return slot->rows[0][0][1] == 4 ? 0 : 2;
        }
    "#;

    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn fixed_array_typedef_row_pointer_array_alias_retains_safety_boundaries() {
    let deeper = r#"
        typedef int Row[2];
        typedef Row *Rows[1][2];
        int main(void) { return 0; }
    "#;
    assert!(
        interpret(deeper)
            .unwrap_err()
            .to_string()
            .contains("more than two dimensions")
    );

    let incompatible = r#"
        typedef int Row[2];
        typedef int WideRow[3];
        typedef Row *Rows[1];
        typedef WideRow *WideRows[1];
        int main(void) {
            int values[1][3] = {{1, 2, 3}};
            WideRows wide = {values};
            Rows rows = {wide[0]};
            return 0;
        }
    "#;
    let error = interpret(incompatible).unwrap_err().to_string();
    assert!(error.contains("2 columns"), "{error}");

    let bounds = r#"
        typedef int Row[2];
        typedef Row *Rows[1];
        int main(void) {
            int values[1][2] = {{1, 2}};
            Rows rows = {values};
            return rows[1][0][0];
        }
    "#;
    assert!(
        interpret(bounds)
            .unwrap_err()
            .to_string()
            .contains("out of bounds")
    );

    let expired = r#"
        typedef int Row[2];
        typedef Row *Rows[1];
        int main(void) {
            Rows rows;
            {
                int values[1][2] = {{1, 2}};
                rows[0] = values;
            }
            return rows[0][0][0];
        }
    "#;
    let error = interpret(expired).unwrap_err().to_string();
    assert!(error.contains("out-of-scope"), "{error}");
}
