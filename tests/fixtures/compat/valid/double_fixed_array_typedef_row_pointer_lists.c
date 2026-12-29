typedef double Row[2];

double values[2][2] = {{1.0, 2.0}, {3.0, 4.0}};
int marker = 0;

Row *first_row(void) {
    marker = marker * 10 + 1;
    return values;
}

Row *second_row(void) {
    marker = marker * 10 + 2;
    return values + 1;
}

Row *file_first = values, *file_second = values + 1;

int main(void) {
    static Row *static_first = values, *static_second = values + 1;
    Row *first = first_row(), *second = second_row();

    if (marker != 12) return 1;
    if (file_first[0][0] != 1.0 || file_second[0][1] != 4.0) return 2;
    if (static_first[0][0] != 1.0 || static_second[0][1] != 4.0) return 3;

    for (Row *loop_first = values, *loop_second = loop_first + 1; 1; ) {
        if (loop_first[0][1] != 2.0 || loop_second[0][0] != 3.0) return 4;
        if (first[0][0] != 1.0 || second[0][1] != 4.0) return 5;
        return 0;
    }

    return 6;
}
