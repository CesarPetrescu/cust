struct Table { double rows[2][2]; };

int main(void) {
    double values[2][2] = {{1.0, 2.0}, {3.0, 4.0}};
    double (*row)[2] = &values[1];
    int marker = 0;

    if (row[-1][1] != 2.0) return 1;
    row[marker++ - 1][1] = 6.0;
    if (marker != 1 || values[0][1] != 6.0) return 2;
    row[-1][marker++ - 1] += 2.0;
    if (marker != 2 || values[0][0] != 3.0) return 3;

    double (*literal_row)[2] =
        &((struct Table){{{1.0, 2.0}, {3.0, 4.0}}}).rows[1];
    literal_row[-1][0] = 5.0;
    if (literal_row[-1][0] != 5.0) return 4;
    return 0;
}
