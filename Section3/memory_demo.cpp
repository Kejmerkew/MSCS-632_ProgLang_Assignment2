#include <iostream>

int main() {
    // allocate on heap
    int* numbers = new int[3];

    numbers[0] = 1;
    numbers[1] = 2;
    numbers[2] = 3;

    std::cout << "Numbers: "
              << numbers[0] << " " << numbers[1] << " " << numbers[2] << "\n";

    // MUST free manually, or memory leak
    delete[] numbers;               
    return 0;
}
