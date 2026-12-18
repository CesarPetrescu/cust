struct Table { double rows[2][2]; };

int main(void) {
    int index = 0;
    double (*row)[2] = &((struct Table){{{1.0, 2.0}, {3.0, 4.0}}}).rows[index++];
    if (index != 1 || row[1][0] != 3.0) return 1;
    row[1][1] = 8.0;
    if (row[1][1] != 8.0) return 2;
    if (sizeof(&((struct Table){{{5.0, 6.0}, {7.0, 8.0}}}).rows[index++]) != sizeof(row)
        || index != 1) return 3;
    return 14;
}
