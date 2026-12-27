union Number { int value; };

union Number values[1][2] = {
    {{1}, {4}}
};

union Number (*get_row(void))[2] {
    return values;
}

int main(void) {
    return get_row()[0][1].value;
}
