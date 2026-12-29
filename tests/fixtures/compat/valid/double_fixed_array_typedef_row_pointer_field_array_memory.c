void *memcpy(void *, const void *, unsigned long int);
void *memmove(void *, const void *, unsigned long int);
int memcmp(const void *, const void *, unsigned long int);
void *memset(void *, int, unsigned long int);
void *memchr(const void *, int, unsigned long int);
typedef double Row[2];
struct View { Row *rows[2]; };
struct Outer { struct View views[2]; };

int main(void) {
    double values[3][2] = {{1.0, 2.0}, {3.0, 4.0}, {5.0, 6.0}};
    struct View view;
    view.rows[0] = values;
    view.rows[1] = values + 1;
    struct View *slot = &view;
    if (memcpy(view.rows[0], view.rows[1], sizeof(values[0])) != view.rows[0]) return 1;
    if (memcmp(view.rows[0], view.rows[1], sizeof(values[0])) != 0) return 2;
    if (memmove(slot->rows[0], view.rows[0], sizeof(values[0])) != slot->rows[0]) return 3;
    if (memset(view.rows[1], 0, sizeof(values[0])) != view.rows[1]) return 4;
    if (memchr(view.rows[1], 0, sizeof(values[0])) != view.rows[1]) return 5;

    struct Outer outer;
    outer.views[0].rows[0] = values;
    outer.views[1].rows[1] = values + 1;
    struct Outer *outer_slot = &outer;
    outer_slot->views[0].rows[1] = values + 1;
    if (memset(outer.views[0].rows[0], 0, sizeof(values[0])) != outer.views[0].rows[0]) return 6;
    if (memset(outer_slot->views[0].rows[1], 0, sizeof(values[0])) != outer_slot->views[0].rows[1]) return 7;
    return 0;
}
