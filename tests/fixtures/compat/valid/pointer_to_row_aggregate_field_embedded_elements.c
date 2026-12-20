struct View { double (*rows)[2]; };
struct Outer { struct View items[1]; };

int main(void) {
    double values[3][2] = {{1.0, 2.0}, {3.0, 4.0}, {5.0, 6.0}};
    struct Outer views = {{{values + 1}}};
    views.items[0].rows[-1][1] += 1.0;
    if (values[0][1] != 3.0) return 1;

    struct Outer assigned = {{{values}}};
    assigned.items[0].rows = values + 1;
    assigned.items[0].rows[0][0] = 7.0;
    if (values[1][0] != 7.0) return 2;

    if (sizeof(assigned.items[0].rows[0][0]) != sizeof(values[0][0])) return 3;
    return 0;
}
