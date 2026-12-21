void *memcpy(void *destination, const void *source, unsigned long int count);
void *memmove(void *destination, const void *source, unsigned long int count);
int memcmp(const void *left, const void *right, unsigned long int count);
void *memset(void *destination, int value, unsigned long int count);
void *memchr(const void *source, int value, unsigned long int count);

struct Real {
    double value;
    double values[2];
};

int main(void) {
    struct Real source;
    struct Real destination;
    struct Real moved;

    memset(&source, 0, sizeof(source));
    memset(&destination, 0, sizeof(destination));
    memset(&moved, 0, sizeof(moved));
    source.value = 1.5;
    source.values[0] = 2.5;
    source.values[1] = 3.5;

    if (memcpy(&destination, &source, sizeof(source)) != &destination) return 1;
    if (destination.value != 1.5 || destination.values[1] != 3.5) return 2;
    if (memcmp(&destination, &source, sizeof(source)) != 0) return 3;
    if (memmove(&moved, &destination, sizeof(destination)) != &moved) return 4;
    if (memcmp(&moved, &source, sizeof(source)) != 0) return 5;
    if (memset(&destination, 0, sizeof(destination)) != &destination) return 6;
    if (memchr(&destination, 0, sizeof(destination)) == 0) return 7;
    {
        double *selected = memchr(&destination, 0, sizeof(destination));
        if (selected != &destination.value) return 8;
        char *bytes = memchr(&destination, 0, sizeof(destination));
        if (bytes != (char *)&destination) return 9;
    }

    return 0;
}
