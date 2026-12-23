typedef double Matrix[2][2];
typedef double Scores[2];

static int calls;

static double next_value(void) {
    calls += 1;
    return 3.5;
}

int main(void) {
    double *element = &((double[2][2]){{1.5, 2.5}, {3.5, 4.5}})[1][0];
    if (*element != 3.5) return 5;
    *element = 7.5;

    double (*row)[2] = (Matrix){{1.5, 2.5}, {3.5, 4.5}};
    row[0][1] = 5.5;

    double (*scores)[2] = (Scores[2]){{5.5, 6.5}, {7.5, 8.5}};
    int size = sizeof((double[2][3]){{next_value(), 2, 3}, {4, 5, 6}});
    if (calls != 0 || size != 6 * sizeof(double)) return 1;
    if (*element != 7.5 || row[0][1] != 5.5 || scores[1][1] != 8.5) return 2;
    if (sizeof(((double[1][2]){{3.5, 4.5}})[0]) != 2 * sizeof(double)) return 3;
    if (sizeof(((double[1][2]){{3.5, 4.5}})[0][0]) != sizeof(double)) return 4;
    return 0;
}
