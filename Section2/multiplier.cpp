#include <iostream>
#include <functional>
using namespace std;

function<int(int)> make_multiplier(int factor){
    return [factor](int x) {return x * factor; };   //lambda closure
}

int main(){
    auto quadruple_number = make_multiplier(4);
    cout << quadruple_number(5) << endl;            //Output: 20
    cout << quadruple_number(10) << endl;           //Output: 40
   return 0;
}