struct Pair { int x; int y; };
typedef struct Pair Row[2];

int read_row(Row *);

Row *returned_row(Row *row) {
    return row;
}

int read_row(Row *row) {
    return returned_row(row)[0][1].y;
}

int write_row(Row *row) {
    returned_row(row)[0][0].x = 9;
    return returned_row(row)[0][0].x;
}

int main(void) {
    Row values[3] = {
        {{1, 2}, {3, 4}},
        {{5, 6}, {7, 8}},
        {{9, 10}, {11, 12}}
    };
    Row *start = values;
    Row *end = start + 2;
    int difference = end - start;
    int forwarded = read_row(start + 1);
    int written = write_row(start);
    return difference + forwarded + written;
}
