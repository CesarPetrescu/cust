typedef int Matrix[2][2];
typedef int Scores[2];
typedef char CharMatrix[1][2];
typedef _Bool BoolMatrix[1][2];

_Static_assert(sizeof((int[1][2]){{1, 2}}) == 2 * sizeof(int), "size");

int calls;

int next_value(void) {
    calls += 1;
    return 3;
}

int main(void) {
    int *element = &((int[2][2]){{1, 2}, {3, 4}})[1][0];
    *element = 7;

    int (*row)[2] = (Matrix){{1, 2}, {3, 4}};
    row[0][1] = 5;

    int (*scores)[2] = (Scores[3]){{1, 2}, {3, 4}, {5, 6}};
    if (scores[2][1] != 6) return 4;
    if (sizeof(((int[1][2]){{3, 4}})[0]) != 2 * sizeof(int)) return 5;
    if (sizeof(((int[1][2]){{3, 4}})[0][0]) != sizeof(int)) return 6;

    char *character = &((CharMatrix){{6, 7}})[0][1];
    *character = 8;

    _Bool *bit = &((BoolMatrix){{0, 1}})[0][0];
    *bit = 1;

    int size = sizeof((int[2][3]){{next_value(), 2, 3}, {4, 5, 6}});
    if (calls != 0 || size != 6 * sizeof(int)) return 1;
    if (*element != 7 || row[0][1] != 5) return 2;
    if (*character != 8 || *bit != 1) return 3;
    return 0;
}
