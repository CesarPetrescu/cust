typedef int IntRow[2];
typedef double DoubleRow[2];
typedef char CharRow[2];
typedef _Bool BoolRow[2];

struct Sample {
    IntRow ints[2];
    DoubleRow doubles[2];
    CharRow chars[2];
    BoolRow bools[2];
};

int main(void) {
    struct Sample sample = {
        {{1, 2}, {3, 4}},
        {{1.5, 2.5}, {3.5, 4.5}},
        {{'A', 'B'}, {'C', 'D'}},
        {{1, 0}, {1, 1}}
    };
    struct Sample *slot = &sample;
    int row = 0;

    sample.ints[row++][1] += 2;
    slot->doubles[1][0] = 5.5;
    sample.chars[0][1] = 'Z';
    slot->bools[0][0] = 0;

    if (sample.ints[0][1] != 4 || row != 1) return 1;
    if (sample.doubles[1][0] != 5.5) return 2;
    if (sample.chars[0][1] != 'Z' || sample.chars[1][0] != 'C') return 3;
    if (sample.bools[0][0] || sample.bools[0][1] || !sample.bools[1][0] || !sample.bools[1][1]) return 4;
    if (sizeof(sample.ints) != 4 * sizeof(int)) return 5;
    if (sizeof(sample.doubles[1]) != 2 * sizeof(double)) return 6;
    if (sizeof(sample.chars[0][0]) != sizeof(char)) return 7;
    if (sizeof(sample.bools[0][0]) != sizeof(_Bool)) return 8;
    return 0;
}
