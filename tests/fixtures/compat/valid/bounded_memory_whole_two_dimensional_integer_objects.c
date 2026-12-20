void *memcpy(void *, const void *, unsigned long int);
void *memmove(void *, const void *, unsigned long int);
int memcmp(const void *, const void *, unsigned long int);
void *memset(void *, int, unsigned long int);
void *memchr(const void *, int, unsigned long int);

int main(void) {
    int source[2][2] = {{1, 2}, {3, 4}};
    int destination[2][2] = {{0}};

    if (memcpy(destination, source, sizeof(source)) != destination) return 1;
    if (destination[0][0] != 1 || destination[0][1] != 2) return 2;
    if (destination[1][0] != 3 || destination[1][1] != 4) return 3;
    if (memcmp(destination, source, sizeof(source)) != 0) return 4;
    if (memmove(destination, destination, sizeof(destination)) != destination) return 5;
    if (memset(destination, 0, sizeof(destination)) != destination) return 6;
    if (destination[0][0] != 0 || destination[1][1] != 0) return 7;
    if (memchr(destination, 0, sizeof(destination)) != destination) return 8;
    if (memchr(destination, 255, 0) != 0) return 9;

    {
        int (*copied_row)[2] = memcpy(destination, source, sizeof(source));
        if (copied_row[1][1] != 4) return 10;
    }
    return 0;
}
