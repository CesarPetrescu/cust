int add(x, y)
int x, y;
{
    return x + y;
}

int combine(x, y)
int y;
int x;
{
    x = x * 10 + y;
    return x;
}

int factorial(n)
int n;
{
    return n <= 1 ? 1 : n * factorial(n - 1);
}

int main(void) {
    int marker = 0;
    if (sizeof(add(marker++, 2)) != sizeof(int)) return 1;
    if (marker != 0) return 2;
    if (add(2, 3) != 5) return 3;
    if (combine(4, 6) != 46) return 4;
    if (factorial(4) != 24) return 5;
    return 0;
}
