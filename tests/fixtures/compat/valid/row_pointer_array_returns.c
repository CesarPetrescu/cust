typedef int (*RowPtr)[2];
typedef const int (*ConstRowPtr)[2];
typedef int (* const ConstSlotRowPtr)[2];
struct View { RowPtr rows[2]; };
struct ConstView { ConstRowPtr rows[1]; };
struct SlotView { ConstSlotRowPtr rows[1]; };
RowPtr *select_rows(struct View *view) { return view->rows; }
const RowPtr *select_const_slots(struct View *view) { return view->rows; }
ConstRowPtr *select_const_rows(struct ConstView *view) { return view->rows; }
ConstSlotRowPtr *select_slot_rows(struct SlotView *view) { return view->rows; }
int main(void) {
    int values[2][2] = {{1, 2}, {3, 4}};
    int constants[1][2] = {{5, 7}};
    struct View view = {{values, values + 1}};
    struct ConstView const_view = {{constants}};
    struct SlotView slot_view = {{constants}};
    RowPtr *rows = select_rows(&view);
    const RowPtr *direct_const_rows = select_const_slots(&view);
    ConstRowPtr *const_rows = select_const_rows(&const_view);
    ConstSlotRowPtr *slot_rows = select_slot_rows(&slot_view);
    int marker = 0;
    if (rows[0][0][1] != 2) return 1;
    if (direct_const_rows[0][0][1] != 2) return 7;
    rows[0] = values + 1;
    if (rows[0][0][0] != 3) return 2;
    if (const_rows[0][0][1] != 7) return 3;
    if (slot_rows[0][0][1] != 7) return 4;
    if (sizeof(select_rows(&view)[marker++][0][marker++]) != sizeof(int)) return 5;
    if (marker != 0) return 6;
    return 0;
}
