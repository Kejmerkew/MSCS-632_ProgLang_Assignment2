def make_multiplier(factor):
    def multiply(x):
        return x * factor       # closure captures "factor"
    return multiply

double_number = make_multiplier(2)
print(double_number(5))         #Output: 10
print(double_number(10))        #Output: 20