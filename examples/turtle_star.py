"""Draw a star with a turtle.

Press F5 and a window opens with a turtle that draws. Change `points` or
`size` and run it again.
"""

import turtle

points = 5
size = 200

pen = turtle.Turtle()
pen.color("orange")
pen.width(3)
for _ in range(points):
    pen.forward(size)
    pen.right(180 - 180 / points)

turtle.done()
