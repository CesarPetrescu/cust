struct View { double (*rows)[2]; };

int read(struct View view) {
    struct View copy = view;
    return (int)(copy.rows[1][0] * 1);
}

int main(void) {
    double values[2][2] = {{1.0, 2.0}, {3.0, 4.0}};
    struct View view = {values};
    return (int)read(view);
}
