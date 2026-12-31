void *memcpy(void *, const void *, unsigned long int);
void *memmove(void *, const void *, unsigned long int);
int memcmp(const void *, const void *, unsigned long int);
void *memset(void *, int, unsigned long int);
void *memchr(const void *, int, unsigned long int);

int main(void) {
    int source[2][2] = {{1, 2}, {3, 4}};
    int destination[2][2] = {{0}};
    if (memcpy(&destination, &source, sizeof(source)) != destination) return 1;
    if (destination[0][0] != 1 || destination[0][1] != 2) return 2;
    if (destination[1][0] != 3 || destination[1][1] != 4) return 3;
    if (memcmp(&destination, &source, sizeof(source)) != 0) return 4;
    if (memmove(&destination, &source, sizeof(source)) != destination) return 5;
    if (memset(&destination, 0, sizeof(destination)) != destination) return 6;
    if (destination[0][0] != 0 || destination[1][1] != 0) return 7;
    char *found = memchr(&destination, 0, sizeof(destination));
    if (found == 0) return 8;
    if (sizeof(memcpy(&destination, &source, sizeof(source))) != sizeof(void *)) return 9;

    _Bool flags[2][2] = {{1, 0}, {0, 1}};
    char bytes[2][2] = {{1, 2}, {3, 4}};
    double numbers[2][2] = {{1.5, 2.5}, {3.5, 4.5}};
    (void)memset(&flags, 0, sizeof(flags));
    (void)memset(&bytes, 0, sizeof(bytes));
    (void)memset(&numbers, 0, sizeof(numbers));
    if (flags[0][0] != 0 || bytes[1][1] != 0) return 10;
    if (memchr(&numbers, 0, sizeof(numbers)) == 0) return 11;
    return 0;
}
