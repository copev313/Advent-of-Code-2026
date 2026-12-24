"""Generate a repair with OR-Tools.

uv run --python 3.13 --with ortools python scripts/day9_repair.py INPUT OUTPUT
"""

import argparse
from pathlib import Path

from ortools.sat.python import cp_model

DIRECTIONS = ((-1, 0), (0, 1), (1, 0), (0, -1))
SHAPES = {"|": 5, "-": 10, "F": 6, "7": 12, "L": 3, "J": 9}
TILES = {mask: tile for tile, mask in SHAPES.items()}
COSTS = {5: 2, 10: 3, 6: 5, 12: 7, 3: 11, 9: 13}


def repair(lines: list[str]) -> tuple[list[str], int]:
    if not lines or not lines[0] or any(len(row) != len(lines[0]) for row in lines):
        raise ValueError("board must be a nonempty rectangle")
    if any(cell not in ".#|-F7LJ" for row in lines for cell in row):
        raise ValueError("invalid board tile")
    height, width = len(lines), len(lines[0])
    cells = [(r, c) for r in range(height) for c in range(width) if lines[r][c] != "#"]
    if len(cells) < 4:
        raise ValueError("a circuit requires at least four trace tiles")
    ids = {cell: index for index, cell in enumerate(cells)}
    model = cp_model.CpModel()
    edges = {}
    arcs = []
    for (row, col), source in ids.items():
        for dr, dc in DIRECTIONS:
            destination = ids.get((row + dr, col + dc))
            if destination is not None:
                edge = model.new_bool_var(f"edge_{source}_{destination}")
                edges[source, destination] = edge
                arcs.append((source, destination, edge))

    # Every trace is mandatory: one directed circuit rules out disconnected loops.
    model.add_circuit(arcs)
    for (row, col), source in ids.items():
        tile = lines[row][col]
        if tile not in SHAPES:
            continue
        for direction, (dr, dc) in enumerate(DIRECTIONS):
            destination = ids.get((row + dr, col + dc))
            connected = bool(SHAPES[tile] & (1 << direction))
            if destination is None:
                if connected:
                    raise ValueError("fixed trace connects to an obstruction or edge")
                continue
            # Either orientation represents the same physical wire.
            model.add(edges[source, destination] + edges[destination, source] == int(connected))

    solver = cp_model.CpSolver()
    solver.parameters.max_time_in_seconds = 240
    solver.parameters.num_search_workers = 8
    status = solver.solve(model)
    if status not in (cp_model.OPTIMAL, cp_model.FEASIBLE):
        raise RuntimeError(f"no repair found: {solver.status_name(status)}")

    masks = [0] * len(cells)
    for source, destination, edge in arcs:
        if solver.boolean_value(edge):
            row, col = cells[source]
            other_row, other_col = cells[destination]
            direction = DIRECTIONS.index((other_row - row, other_col - col))
            masks[source] |= 1 << direction
            masks[destination] |= 1 << ((direction + 2) % 4)
    result = [
        "".join("#" if (r, c) not in ids else TILES[masks[ids[r, c]]] for c in range(width))
        for r in range(height)
    ]
    score = sum(COSTS[masks[i]] * (1 + r + 1000 * c) for (r, c), i in ids.items())
    return result, score


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("input", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    board, score = repair(args.input.read_text().splitlines())
    args.output.write_text("\n".join(board) + "\n")
    print(score)


if __name__ == "__main__":
    main()
