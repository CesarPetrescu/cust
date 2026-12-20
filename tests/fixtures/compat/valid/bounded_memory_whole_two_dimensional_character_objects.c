void *memcpy(void *, const void *, unsigned long int);
void *memmove(void *, const void *, unsigned long int);
int memcmp(const void *, const void *, unsigned long int);
void *memset(void *, int, unsigned long int);
void *memchr(const void *, int, unsigned long int);

int main(void) {
    char source[2][3] = {{'a', 'b', 'c'}, {'d', 'e', 'f'}};
    char destination[2][3] = {{0}};

    if (memcpy(destination, source, sizeof(source)) != destination) return 1;
    if (destination[0][0] != 'a' || destination[0][2] != 'c') return 2;
    if (destination[1][0] != 'd' || destination[1][2] != 'f') return 3;
    if (memcmp(destination, source, sizeof(source)) != 0) return 4;
    if (memmove(destination, destination, sizeof(destination)) != destination) return 5;
    if (memset(destination, 0, sizeof(destination)) != destination) return 6;
    if (destination[0][0] != 0 || destination[1][2] != 0) return 7;
    if (memchr(destination, 0, sizeof(destination)) != destination) return 8;
    if (memchr(destination, 'x', 0) != 0) return 9;

    {
        char (*copied_row)[3] = memcpy(destination, source, sizeof(source));
        if (copied_row[1][2] != 'f') return 10;
        char (*moved_row)[3] = memmove(destination, source, sizeof(source));
        if (moved_row[1][2] != 'f') return 11;
        char (*filled_row)[3] = memset(destination, 0, sizeof(destination));
        if (filled_row[1][2] != 0) return 12;
    }

    {
        char values[2][3] = {{0}};
        void *result = memset(values, 0, sizeof(values));
        void *row = values;
        void *cell = values[0];
        if (result != row || result != cell || row != cell) return 13;
    }
    return 0;
}
