void *memcpy(void *, const void *, unsigned long int);
void *memmove(void *, const void *, unsigned long int);
int memcmp(const void *, const void *, unsigned long int);
void *memset(void *, int, unsigned long int);
void *memchr(const void *, int, unsigned long int);

int main(void) {
    double source[2][2] = {{1.0, 2.0}, {3.0, 4.0}};
    double destination[2][2] = {{0.0}};

    if (memcpy(destination, source, sizeof(source)) != destination) return 1;
    if (destination[0][0] != 1.0 || destination[0][1] != 2.0) return 2;
    if (destination[1][0] != 3.0 || destination[1][1] != 4.0) return 3;
    if (memcmp(destination, source, sizeof(source)) != 0) return 4;
    if (memmove(destination, destination, sizeof(destination)) != destination) return 5;
    if (memset(destination, 0, sizeof(destination)) != destination) return 6;
    if (destination[0][0] != 0.0 || destination[1][1] != 0.0) return 7;
    if (memchr(destination, 0, sizeof(destination)) != destination) return 8;
    if (memchr(destination, 255, 0) != 0) return 9;
    return 0;
}
