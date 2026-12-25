use cust::interpret;

#[test]
fn adjusted_scalar_row_pointer_array_parameters_preserve_pointee_const() {
    let program = r#"
        int write_double(const double (*rows[1])[2]) {
            rows[0][0][0] = 9.0;
            return 0;
        }
        int main(void) {
            double values[1][2] = {{1.5, 2.5}};
            const double (*rows[1])[2] = {values};
            return write_double(rows);
        }
    "#;

    assert_eq!(
        interpret(program).unwrap_err().to_string(),
        "cannot assign through pointer to const"
    );
}

#[test]
fn adjusted_scalar_row_pointer_array_parameters_reject_expired_rows() {
    let program = r#"
        int read_char(char (*rows[1])[2]) {
            return rows[0][0][0];
        }
        int main(void) {
            char (*rows[1])[2];
            {
                char chars[1][2] = {{7, 8}};
                rows[0] = chars;
            }
            return read_char(rows);
        }
    "#;

    let error = interpret(program).unwrap_err().to_string();
    assert!(error.contains("scope"), "unexpected error: {error}");
}

#[test]
fn adjusted_scalar_row_pointer_array_parameter_sizeof_is_non_evaluating() {
    let program = r#"
        int probe(
            double (*double_rows[1])[2],
            char (*char_rows[1])[2],
            _Bool (*bool_rows[1])[2]
        ) {
            int marker = 0;
            if (sizeof(double_rows[marker++][0][marker++]) != sizeof(double)) return 1;
            if (sizeof(char_rows[marker++][0][marker++]) != sizeof(char)) return 2;
            if (sizeof(bool_rows[marker++][0][marker++]) != sizeof(_Bool)) return 3;
            return marker;
        }
        int main(void) {
            double doubles[1][2] = {{1.5, 2.5}};
            char chars[1][2] = {{3, 4}};
            _Bool flags[1][2] = {{0, 1}};
            double (*double_rows[1])[2] = {doubles};
            char (*char_rows[1])[2] = {chars};
            _Bool (*bool_rows[1])[2] = {flags};
            return probe(double_rows, char_rows, bool_rows);
        }
    "#;

    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn adjusted_direct_row_pointer_array_parameter_decays_to_pointer() {
    let program = r#"
        int read_rows(int (*rows[2])[2]) {
            return rows[1][0][1];
        }
        int main(void) {
            int values[2][2] = {{1, 2}, {3, 4}};
            int (*rows[2])[2] = {values, values + 1};
            return read_rows(rows);
        }
    "#;

    assert_eq!(interpret(program), Ok(4));
}

#[test]
fn adjusted_direct_double_row_pointer_array_parameter_decays_to_pointer() {
    let program = r#"
        int read_rows(double (*rows[2])[2]) {
            return rows[1][0][1] == 4.5 ? 0 : 1;
        }
        int main(void) {
            double values[2][2] = {{1.5, 2.5}, {3.5, 4.5}};
            double (*rows[2])[2] = {values, values + 1};
            return read_rows(rows);
        }
    "#;

    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn adjusted_typedef_char_row_pointer_array_parameter_assigns_and_writes_rows() {
    let program = r#"
        typedef char (*CharRowPtr)[2];
        int write_char(CharRowPtr rows[1], char values[1][2]) {
            rows[0] = values;
            rows[0][0][1] = 'Z';
            return values[0][1] == 'Z' ? 0 : 1;
        }
        int main(void) {
            char chars[1][2] = {{'a', 'b'}};
            char other[1][2] = {{'x', 'y'}};
            CharRowPtr rows[1] = {other};
            if (write_char(rows, chars) != 0) return 1;
            return rows[0] == chars ? 0 : 2;
        }
    "#;

    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn adjusted_typedef_bool_row_pointer_array_parameter_normalizes_writes() {
    let program = r#"
        typedef _Bool (*BoolRowPtr)[2];
        int write_bool(BoolRowPtr rows[1], _Bool values[1][2]) {
            rows[0] = values;
            rows[0][0][0] = 7;
            return values[0][0] == 1 ? 0 : 1;
        }
        int main(void) {
            _Bool flags[1][2] = {{0, 1}};
            _Bool other[1][2] = {{1, 0}};
            BoolRowPtr rows[1] = {other};
            if (write_bool(rows, flags) != 0) return 1;
            return rows[0] == flags ? 0 : 2;
        }
    "#;

    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn adjusted_typedef_row_pointer_array_parameter_decays_to_pointer() {
    let program = r#"
        typedef int (*RowPtr)[2];
        int read_rows(RowPtr rows[2]) {
            return rows[1][0][1];
        }
        int main(void) {
            int values[2][2] = {{1, 2}, {3, 4}};
            RowPtr rows[2] = {values, values + 1};
            return read_rows(rows);
        }
    "#;

    assert_eq!(interpret(program), Ok(4));
}

#[test]
fn adjusted_typedef_const_row_pointer_array_parameter_assigns_row_slots() {
    let program = r#"
        typedef const int (*RowPtr)[2];
        int write_slot(RowPtr rows[1], int values[1][2]) {
            rows[0] = values;
            return rows[0][0][0] == 1 ? 0 : 1;
        }
        int main(void) {
            int values[1][2] = {{1, 2}};
            RowPtr rows[1] = {values};
            return write_slot(rows, values);
        }
    "#;

    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn adjusted_direct_const_row_pointer_array_parameter_rejects_mutable_rows() {
    let program = r#"
        int read_rows(const int (*rows[1])[2]) {
            return rows[0][0][0];
        }
        int main(void) {
            int values[1][2] = {{1, 2}};
            int (*rows[1])[2] = {values};
            return read_rows(rows);
        }
    "#;

    assert!(interpret(program).is_err());
}

#[test]
fn adjusted_row_pointer_array_parameters_forward_without_copies() {
    let program = r#"
        int set_rows(int (*rows[2])[2]) {
            rows[1][0][1] = 9;
            return rows[1][0][1];
        }
        int forward_rows(int (*rows[2])[2]) {
            return set_rows(rows);
        }
        int main(void) {
            int values[2][2] = {{1, 2}, {3, 4}};
            int (*rows[2])[2] = {values, values + 1};
            if (forward_rows(rows) != 9) return 1;
            return rows[1][0][1] == 9 ? 0 : 2;
        }
    "#;

    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn adjusted_row_pointer_array_parameters_sizeof_is_non_evaluating() {
    let program = r#"
        int read_rows(int (*rows[2])[2]) {
            int marker = 0;
            if (sizeof(rows) != sizeof(rows[0])) return 1;
            if (sizeof(rows[0][0]) != 2 * sizeof(int)) return 2;
            if (sizeof(rows[marker++][0][marker++]) != sizeof(int)) return 3;
            if (marker != 0) return 4;
            return 0;
        }
        int main(void) {
            int values[2][2] = {{1, 2}, {3, 4}};
            int (*rows[2])[2] = {values, values + 1};
            return read_rows(rows);
        }
    "#;

    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn adjusted_row_pointer_array_parameters_preserve_pointee_const() {
    let valid = r#"
        int read_rows(const int (*rows[2])[2]) {
            return rows[1][0][1];
        }
        int main(void) {
            int values[2][2] = {{1, 2}, {3, 4}};
            const int (*rows[2])[2] = {values, values + 1};
            return read_rows(rows);
        }
    "#;
    assert_eq!(interpret(valid), Ok(4));

    let invalid = r#"
        int write_rows(const int (*rows[1])[2]) {
            rows[0][0][0] = 9;
            return 0;
        }
        int main(void) {
            int values[1][2] = {{1, 2}};
            const int (*rows[1])[2] = {values};
            return write_rows(rows);
        }
    "#;
    assert_eq!(
        interpret(invalid).unwrap_err().to_string(),
        "cannot assign through pointer to const"
    );
}

#[test]
fn adjusted_row_pointer_array_parameter_slots_remain_reassignable() {
    let program = r#"
        int move_rows(const int (*rows[2])[2], const int (*other[2])[2]) {
            rows = other;
            return rows[1][0][1];
        }
        int main(void) {
            int values[2][2] = {{1, 2}, {3, 4}};
            const int (*rows[2])[2] = {values, values + 1};
            const int (*other[2])[2] = {values + 1, values};
            return move_rows(rows, other) == 2 ? 0 : 1;
        }
    "#;

    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn adjusted_row_pointer_array_parameters_preserve_const_slots() {
    let program = r#"
        int write_slot(int (* const rows[1])[2], int values[1][2]) {
            rows[0] = values;
            return 0;
        }
        int main(void) {
            int values[1][2] = {{1, 2}};
            int (* const rows[1])[2] = {values};
            return write_slot(rows, values);
        }
    "#;

    assert!(
        interpret(program)
            .unwrap_err()
            .to_string()
            .contains("const")
    );
}

#[test]
fn adjusted_row_pointer_array_parameters_reject_out_of_bounds_rows() {
    let program = r#"
        int read_rows(int (*rows[2])[2]) {
            return rows[0][2][0];
        }
        int main(void) {
            int values[1][2] = {{1, 2}};
            int (*rows[1])[2] = {values};
            return read_rows(rows);
        }
    "#;

    assert!(
        interpret(program)
            .unwrap_err()
            .to_string()
            .contains("out of bounds")
    );
}

#[test]
fn adjusted_row_pointer_array_parameters_reject_expired_rows() {
    let program = r#"
        int read_rows(int (*rows[1])[2]) {
            return rows[0][0][0];
        }
        int main(void) {
            int (*rows[1])[2];
            {
                int values[1][2] = {{7, 8}};
                rows[0] = values;
            }
            return read_rows(rows);
        }
    "#;

    let error = interpret(program).unwrap_err().to_string();
    assert!(error.contains("scope"), "unexpected error: {error}");
}

#[test]
fn adjusted_row_pointer_array_parameters_preserve_bracket_const_slot() {
    let program = r#"
        int move_rows(int (*rows[const 1])[2], int (*other[1])[2]) {
            rows = other;
            return 0;
        }
        int main(void) {
            int values[1][2] = {{1, 2}};
            int (*rows[1])[2] = {values};
            int (*other[1])[2] = {values};
            return move_rows(rows, other);
        }
    "#;

    assert_eq!(
        interpret(program).unwrap_err().to_string(),
        "cannot assign to const variable 'rows'"
    );
}

#[test]
fn adjusted_row_pointer_array_parameters_accept_unsized_outer_array() {
    let program = r#"
        int read_rows(int (*rows[])[2]) {
            return rows[1][0][1];
        }
        int main(void) {
            int values[2][2] = {{1, 2}, {3, 4}};
            int (*rows[2])[2] = {values, values + 1};
            return read_rows(rows);
        }
    "#;

    assert_eq!(interpret(program), Ok(4));
}

#[test]
fn adjusted_row_pointer_array_parameters_reject_incompatible_row_width() {
    let program = r#"
        int read_rows(int (*rows[1])[2]) {
            return rows[0][0][0];
        }
        int main(void) {
            int values[1][3] = {{1, 2, 3}};
            int (*rows[1])[3] = {values};
            return read_rows(rows);
        }
    "#;

    assert!(interpret(program).unwrap_err().to_string().contains("row"));
}

#[test]
fn adjusted_row_pointer_array_parameters_match_prototypes() {
    let program = r#"
        int read_rows(int (*rows[2])[2]);
        int read_rows(int (*rows[2])[2]) {
            return rows[1][0][1];
        }
        typedef int (*RowPtr)[2];
        int read_typedef(RowPtr rows[2]);
        int read_typedef(RowPtr rows[2]) {
            return rows[0][1][0];
        }
        int main(void) {
            int values[2][2] = {{1, 2}, {3, 4}};
            RowPtr rows[2] = {values, values + 1};
            if (read_rows(rows) != 4) return 1;
            return read_typedef(rows) == 3 ? 0 : 2;
        }
    "#;

    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn adjusted_row_pointer_array_parameter_supports_row_slot_compound_assignment() {
    let program = r#"
        int advance_rows(int (*rows[1])[2]) {
            rows[0] += 1;
            return rows[0][0][0];
        }
        int main(void) {
            int values[2][2] = {{1, 2}, {3, 4}};
            int (*rows[1])[2] = {values};
            return advance_rows(rows) == 3 ? 0 : 1;
        }
    "#;

    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn bracket_const_parameter_still_allows_mutable_row_slots() {
    let program = r#"
        int write_rows(int (*rows[const 1])[2], int values[1][2]) {
            rows[0] = values;
            return rows[0][0][0];
        }
        int main(void) {
            int values[1][2] = {{1, 2}};
            int (*rows[1])[2] = {values};
            return write_rows(rows, values) == 1 ? 0 : 1;
        }
    "#;

    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn adjusted_row_pointer_array_matching_const_slots_accept_calls_and_forwarding() {
    let program = r#"
        int read_rows(int (* const rows[1])[2]) {
            return rows[0][0][0];
        }
        int forward_rows(int (* const rows[1])[2]) {
            return read_rows(rows);
        }
        int main(void) {
            int values[1][2] = {{6, 7}};
            int (*rows[1])[2] = {values};
            return forward_rows(rows) == 6 ? 0 : 1;
        }
    "#;

    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn adjusted_row_pointer_array_reassignment_preserves_pointee_const_in_sizeof() {
    let program = r#"
        int move_rows(const int (*rows[2])[2], const int (*other[2])[2]) {
            rows = other;
            if (sizeof(rows[0][0][0]) != sizeof(int)) return 1;
            return rows[1][0][1];
        }
        int main(void) {
            int values[2][2] = {{1, 2}, {3, 4}};
            const int (*rows[2])[2] = {values, values + 1};
            const int (*other[2])[2] = {values + 1, values};
            return move_rows(rows, other) == 2 ? 0 : 1;
        }
    "#;

    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn adjusted_row_pointer_array_reassignment_does_not_drop_pointee_const() {
    let program = r#"
        int move_rows(const int (*rows[2])[2], const int (*other[2])[2]) {
            rows = other;
            rows[0][0][0] = 9;
            return 0;
        }
        int main(void) {
            int values[2][2] = {{1, 2}, {3, 4}};
            const int (*rows[2])[2] = {values, values + 1};
            const int (*other[2])[2] = {values + 1, values};
            return move_rows(rows, other);
        }
    "#;

    let result = interpret(program);
    assert_eq!(
        result.unwrap_err().to_string(),
        "cannot assign through pointer to const"
    );
}

#[test]
fn adjusted_row_pointer_array_sizeof_reassignment_rejects_pointee_const_loss() {
    let program = r#"
        int move_rows(const int (*rows[2])[2], int (*other[2])[2]) {
            return sizeof(rows = other);
        }
        int main(void) {
            int values[2][2] = {{1, 2}, {3, 4}};
            const int (*rows[2])[2] = {values, values + 1};
            int (*other[2])[2] = {values + 1, values};
            return move_rows(rows, other);
        }
    "#;

    assert!(interpret(program).is_err());
}

#[test]
fn adjusted_row_pointer_array_typedef_and_direct_prototypes_agree() {
    let program = r#"
        typedef int (*RowPtr)[2];
        int read_rows(RowPtr rows[2]);
        int read_rows(int (*rows[2])[2]) {
            return rows[1][0][1];
        }
        int main(void) {
            int values[2][2] = {{1, 2}, {3, 4}};
            RowPtr rows[2] = {values, values + 1};
            return read_rows(rows) == 4 ? 0 : 1;
        }
    "#;

    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn adjusted_row_pointer_array_const_typedef_and_direct_prototypes_agree() {
    let program = r#"
        typedef const int (*RowPtr)[2];
        int read_rows(RowPtr rows[2]);
        int read_rows(const int (*rows[2])[2]) {
            return rows[1][0][1];
        }
        int main(void) {
            int values[2][2] = {{1, 2}, {3, 4}};
            RowPtr rows[2] = {values, values + 1};
            return read_rows(rows) == 4 ? 0 : 1;
        }
    "#;

    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn adjusted_row_pointer_array_unnamed_direct_prototype_parses() {
    let program = r#"
        int read_rows(int (*[2])[2]);
        int read_rows(int (*rows[2])[2]) {
            return rows[1][0][1];
        }
        int main(void) {
            int values[2][2] = {{1, 2}, {3, 4}};
            int (*rows[2])[2] = {values, values + 1};
            return read_rows(rows) == 4 ? 0 : 1;
        }
    "#;

    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn adjusted_row_pointer_array_bracket_const_rejects_increment_in_sizeof() {
    let program = r#"
        int advance_rows(int (*rows[const 1])[2]) {
            return sizeof(rows++);
        }
        int main(void) {
            int values[1][2] = {{1, 2}};
            int (*rows[1])[2] = {values};
            return advance_rows(rows);
        }
    "#;

    assert!(interpret(program).is_err());
}

#[test]
fn adjusted_row_pointer_array_assignment_result_supports_subscripting() {
    let program = r#"
        int move_rows(int (*rows[2])[2], int (*other[2])[2]) {
            (rows = other)[1][0][1] = 9;
            return rows[1][0][1];
        }
        int main(void) {
            int values[2][2] = {{1, 2}, {3, 4}};
            int (*rows[2])[2] = {values, values + 1};
            int (*other[2])[2] = {values, values + 1};
            return move_rows(rows, other) == 9 ? 0 : 1;
        }
    "#;

    assert_eq!(interpret(program), Ok(0));
}

#[test]
fn adjusted_row_pointer_array_increment_result_supports_subscripting() {
    let program = r#"
        int advance_rows(int (*rows[2])[2]) {
            (++rows)[0][0][1] = 9;
            return rows[0][0][1];
        }
        int main(void) {
            int values[2][2] = {{1, 2}, {3, 4}};
            int (*rows[2])[2] = {values, values + 1};
            return advance_rows(rows) == 9 ? 0 : 1;
        }
    "#;

    assert_eq!(interpret(program), Ok(0));
}
