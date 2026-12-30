void *memcpy(void *, const void *, unsigned long int);
void *memmove(void *, const void *, unsigned long int);
int memcmp(const void *, const void *, unsigned long int);
void *memset(void *, int, unsigned long int);
void *memchr(const void *, int, unsigned long int);
typedef int Row[2];
struct View { Row *row; };
struct Rows { Row *rows[2]; };
struct Outer { struct Rows views[2]; };

int main(void) {
    int values[3][2] = {{1, 2}, {3, 4}, {5, 6}};
    struct View view = {values};
    struct View *slot = &view;
    if (memcpy(view.row, values + 1, sizeof(values[0])) != view.row) return 1;
    if (memcmp(view.row, values + 1, sizeof(values[0])) != 0) return 2;
    if (memmove(slot->row, values + 2, sizeof(values[0])) != slot->row) return 3;
    view.row = values + 1;
    if (memset(view.row, 0, sizeof(values[0])) != view.row) return 4;
    if (memchr(view.row, 0, sizeof(values[0])) != view.row) return 5;

    struct Rows rows;
    rows.rows[0] = values;
    rows.rows[1] = values + 2;
    if (memcpy(rows.rows[0], rows.rows[1], sizeof(values[0])) != rows.rows[0]) return 6;
    if (memcmp(rows.rows[0], rows.rows[1], sizeof(values[0])) != 0) return 7;

    struct Outer outer;
    outer.views[0].rows[0] = values;
    outer.views[1].rows[1] = values + 2;
    struct Outer *outer_slot = &outer;
    outer_slot->views[0].rows[1] = values + 2;
    if (memset(outer.views[0].rows[0], 0, sizeof(values[0])) != outer.views[0].rows[0]) return 8;
    if (memset(outer_slot->views[0].rows[1], 0, sizeof(values[0])) != outer_slot->views[0].rows[1]) return 9;
    return 0;
}
