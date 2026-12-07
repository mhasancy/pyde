"""Do something again and again with a loop.

Press F5 to run it. Then press Debug to watch `total` grow one line at a
time, or open the Plotter to see the numbers drawn.
"""

total = 0
for number in range(1, 11):
    total = total + number
    print("number", number, "total", total)

print("The numbers 1 to 10 add up to", total)
