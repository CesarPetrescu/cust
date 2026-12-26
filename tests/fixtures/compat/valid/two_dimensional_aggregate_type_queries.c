struct Pair { int x; int y; };
union Num { int value; };
enum { ROWS = 2, COLUMNS = 3 };

int main(void) {
    int total = 0;
    total += sizeof(struct Pair[ROWS][COLUMNS]) == ROWS * COLUMNS * sizeof(struct Pair);
    total += _Alignof(struct Pair[ROWS][COLUMNS]) == _Alignof(struct Pair);
    total += sizeof(union Num[2][3]) == 6 * sizeof(union Num);
    total += sizeof(struct { int x; }[2][3]) == 6 * sizeof(struct { int x; });
    total += _Alignof(struct { int x; }[2][3]) == _Alignof(struct { int x; });
    return total == 5 ? 0 : 1;
}
