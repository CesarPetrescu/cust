struct Pair { int x; int y; };
typedef struct Pair Row[2];
typedef Row *RowPtr;
typedef const struct Pair ConstRow[2];
typedef ConstRow *ConstRowPtr;

Row values[2] = {
    {{1, 2}, {3, 4}},
    {{5, 6}, {7, 8}}
};
RowPtr file_first = values, file_second = values + 1;

int main(void) {
    static RowPtr first = values, second = values + 1;
    RowPtr local_first = values, local_second = values + 1;
    first[0][0].x = 9;
    if (file_first[0][0].x != 9) return 1;
    if (file_second[0][1].y != 8) return 2;
    if (second[0][0].x != 5) return 3;
    if (local_second[0][1].y != 8) return 4;
    ConstRowPtr const_first = values, const_second = values + 1;
    if (const_first[0][0].x != 9) return 5;
    if (const_second[0][1].y != 8) return 6;
    int marker = 0;
    if (sizeof(local_first[marker++][marker++].x) != sizeof(int)) return 7;
    if (sizeof(local_second[marker++][marker++].y) != sizeof(int)) return 8;
    if (marker != 0) return 9;
    return 0;
}
