struct Pair { int x; int y; };
struct Box { struct Pair values[2][3]; };
struct WideBox { struct Pair values[2][4]; };
typedef struct Pair Row[3];
struct TypedefBox { Row values[2]; };

int direct_elements(void) {
    struct Box box = { .values[1][2] = {21, 22}, .values[0][1] = {3, 4} };
    struct Pair *row = box.values[1];
    row[0].x = 20;
    return box.values[0][1].y + row[0].x + box.values[1][2].y;
}

int direct_rows(void) {
    struct Box box = { .values[1] = {{1, 2}, [1] = {5, 6}, {7, 8}} };
    return box.values[1][0].x + box.values[1][1].x + box.values[1][2].x;
}

int positional_cursor(void) {
    struct WideBox box = { .values[1] = {[2] = {9, 10}, {1, 2}} };
    return box.values[1][2].x + box.values[1][3].x;
}

int typedef_elements(void) {
    struct TypedefBox box = { .values[1][2] = {21, 22}, .values[0][1] = {3, 4} };
    struct Pair *row = box.values[1];
    row[0].x = 20;
    return box.values[0][1].y + row[0].x + box.values[1][2].y;
}

int main(void) {
    if (direct_elements() != 46) return 1;
    if (direct_rows() != 13) return 2;
    if (positional_cursor() != 10) return 3;
    if (typedef_elements() != 46) return 4;
    return 0;
}
