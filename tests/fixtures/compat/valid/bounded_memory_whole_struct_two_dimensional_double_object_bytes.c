void *memcpy(void *destination, const void *source, unsigned long int count);
void *memmove(void *destination, const void *source, unsigned long int count);
int memcmp(const void *left, const void *right, unsigned long int count);
void *memset(void *destination, int value, unsigned long int count);
void *memchr(const void *source, int value, unsigned long int count);

struct Real {
    double values[2][2];
};

int main(void) {
    struct Real source = {{{1.0, 2.0}, {3.0, 4.0}}};
    struct Real destination = {{{0.0}}};
    struct Real moved = {{{0.0}}};

    if (memcpy(&destination, &source, sizeof(source)) != &destination) return 1;
    if (destination.values[0][0] != 1.0 || destination.values[1][1] != 4.0) return 2;
    if (memcmp(&destination, &source, sizeof(source)) != 0) return 3;
    if (memmove(&moved, &destination, sizeof(destination)) != &moved) return 4;
    if (memcmp(&moved, &source, sizeof(source)) != 0) return 5;
    if (memset(&destination, 0, sizeof(destination)) != &destination) return 6;
    if (memchr(&destination, 0, sizeof(destination)) == 0) return 7;

    return 0;
}
