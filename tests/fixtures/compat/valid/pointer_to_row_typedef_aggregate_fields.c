typedef int (*IntRow)[2];
typedef double (*DoubleRow)[2];
typedef char (*CharRow)[2];
typedef _Bool (*BoolRow)[2];

struct Views {
    IntRow ints;
    DoubleRow doubles;
    CharRow chars;
    BoolRow bools;
};

int main(void) {
    int ints[2][2] = {{1, 2}, {3, 4}};
    double doubles[2][2] = {{1.5, 2.5}, {3.5, 4.5}};
    char chars[2][2] = {{1, 2}, {3, 4}};
    _Bool bools[2][2] = {{1, 0}, {0, 1}};
    struct Views views = {ints, doubles, chars, bools};

    if (views.ints[1][0] != 3) return 1;
    if (views.doubles[1][0] != 3.5) return 2;
    if (views.chars[0][1] != 2) return 3;
    if (!views.bools[0][0] || views.bools[0][1]) return 4;

    views.ints[0][0] = 7;
    views.doubles[0][0] = 5.5;
    views.chars[0][0] = 9;
    views.bools[0][1] = 1;
    if (ints[0][0] != 7 || doubles[0][0] != 5.5) return 5;
    if (chars[0][0] != 9 || !bools[0][1]) return 6;
    return 0;
}
