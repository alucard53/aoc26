import sys
sys.setrecursionlimit(5000)

with open("input") as file:
    input = file.read().strip()
    buttons = [i[1:len(i) -1] for i in input.split(" ")]
    operations = []

    for button in buttons:
        if button == "oct":
            def oct_(x): 
                return int(oct(x)[2:])
            operations.append(oct_)

        elif button == "bksp":
            def bksp(x):
                return x // 10
            operations.append(bksp)

        elif button[0] == "*":
            mult_val = int(button[1:])
            def mult(val):
                return lambda x: x * val
            operations.append(mult(mult_val))

        elif button[0] == "/":
            div_val = int(button[1:])
            def div(val):
                return lambda x: x // val
            operations.append(div(div_val))

        elif "->" in button:
            from_, to = button.split("->")
            def curry_change(from_, to):
                def change(x):
                    return int("".join([to if i == from_ else i for i in list(str(x))]))
                return change

            operations.append(curry_change(from_, to))

        else:
            append_val = int(button)
            def append(append_val):
                return lambda x: (x * 10) + append_val
            operations.append(append(append_val))
        
    def dfs(curr_val, result):
        if curr_val > 9999 or curr_val in result:
            return

        result.add(curr_val)

        for operation in operations:
            next_val = operation(curr_val)

            dfs(next_val, result)

    result = set()

    for initial_operation in operations:
        initial_val = initial_operation(0)
        if initial_val in result:
            continue
        dfs(initial_val, result)

    print(sum(result))

