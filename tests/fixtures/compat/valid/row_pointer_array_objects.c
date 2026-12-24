typedef int Row[3];
struct View {
    int (*rows[2])[3];
};
struct Outer {
    struct View views[2];
};
struct SameInner {
    int (*items[1])[2];
};
struct SameOuter {
    struct SameInner items[1];
};
struct DeepView {
    int (*rows[1])[3];
};
struct DeepGroup {
    struct DeepView views[1];
};
struct DeepOuter {
    struct DeepGroup groups[1];
};
struct UserRowField {
    int (*__cust_row)[3];
};
struct IndirectView {
    struct View *view;
};
struct ConstView {
    int (*const rows[1])[3];
};
struct NestedInner {
    int (*rows[1])[2];
    int tag;
};
struct NestedOuter {
    struct NestedInner inner;
    int other;
};
extern int (*forward_rows[2])[3];

int main(void) {
    int values[2][3] = {{1, 2, 3}, {4, 5, 6}};
    int (*direct[2])[3];
    direct[0] = values;
    direct[1] = direct[0] + 1;
    if (direct[1][0][2] != 6) return 1;

    Row *aliased[2];
    aliased[0] = values;
    aliased[1] = aliased[0] + 1;
    if (aliased[1][0][2] != 6) return 2;

    struct View view;
    view.rows[0] = values;
    view.rows[1] = view.rows[0] + 1;
    if (view.rows[1][0][2] != 6) return 3;
    struct View designated = {.rows[1] = values + 1};
    if (designated.rows[1][0][2] != 6) return 23;
    if (sizeof(view.rows) != 2 * sizeof(view.rows[0])) return 4;
    if (sizeof(view.rows[0][0]) != 3 * sizeof(int)) return 5;

    struct Outer outer;
    outer.views[0].rows[0] = values;
    outer.views[1].rows[1] = values + 1;
    struct Outer *slot = &outer;
    slot->views[0].rows[1] = values + 1;
    if (outer.views[1].rows[1][0][2] != 6) return 6;
    if (slot->views[0].rows[1][0][2] != 6) return 7;
    slot[0].views[0].rows[0] = values;
    if (slot[0].views[0].rows[0][0][2] != 3) return 8;

    int same_values[1][2] = {{3, 7}};
    struct SameOuter same = {{{{same_values}}}};
    if (same.items[0].items[0][0][1] != 7) return 9;

    char chars[1][2] = {{3, 4}};
    char (*char_rows[1])[2];
    char_rows[0] = chars;
    if (char_rows[0][0][1] != 4) return 8;

    _Bool bools[1][2] = {{0, 1}};
    _Bool (*bool_rows[1])[2];
    bool_rows[0] = bools;
    if (bool_rows[0][0][1] != 1) return 9;

    double doubles[1][2] = {{1.5, 2.5}};
    double (*double_rows[1])[2];
    double_rows[0] = doubles;
    if (double_rows[0][0][1] != 2.5) return 10;

    struct DeepOuter deep;
    deep.groups[0].views[0].rows[0] = values;
    if (deep.groups[0].views[0].rows[0][0][2] != 3) return 11;

    struct UserRowField user;
    user.__cust_row = values;
    if (user.__cust_row[0][2] != 3) return 12;

    int pick = 0;
    if ((pick ? direct : aliased)[0][0][2] != 3) return 13;

    forward_rows[1] = values + 1;
    if (sizeof(**(forward_rows + 1)) != sizeof(values[0])) return 14;
    if ((**(forward_rows + 1))[2] != 6) return 15;

    struct IndirectView indirect;
    indirect.view = &view;
    struct IndirectView *link = &indirect;
    if (sizeof(link->view->rows[0][0]) != sizeof(values[0])) return 16;
    if (link->view->rows[1][0][2] != 6) return 17;

    struct UserRowField *user_ptr = &user;
    if (sizeof(user_ptr->__cust_row[0]) != sizeof(values[0])) return 18;
    if (user_ptr->__cust_row[0][2] != 3) return 19;

    struct DeepView other;
    other.rows[0] = values;
    (pick ? view.rows : other.rows)[0] = values + 1;
    if (other.rows[0][0][2] != 6) return 20;

    struct ConstView fixed = {{values}};
    if (sizeof((pick ? other.rows : fixed.rows)[0][0]) != sizeof(values[0])) return 21;
    if ((pick ? other.rows : fixed.rows)[0][0][2] != 3) return 22;
    struct NestedOuter nested = {.inner = {.rows[0] = same_values}, 9};
    if (nested.inner.tag != 0 || nested.other != 9) return 24;
    if (nested.inner.rows[0][0][1] != 7) return 25;
    return 0;
}

int (*forward_rows[2])[3];
