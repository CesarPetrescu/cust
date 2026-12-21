typedef double Reals[2];

int read_calls = 0;

double read(const double values[2]);

double read(const double values[2]) {
    read_calls++;
    return values[1];
}

void write(double values[], double value) {
    values[0] = value;
}

double forward(Reals values) {
    values = values + 1;
    return values[0];
}

int main(void) {
    Reals values = {1.5, 3.5};
    write(values, 4.5);
    if (values[0] != 4.5 || read(values) != 3.5) return 1;
    if (read_calls != 1) return 2;
    if (forward(values) != 3.5) return 3;
    if (sizeof(read(values)) != sizeof(double) || read_calls != 1) return 4;
    return 0;
}
