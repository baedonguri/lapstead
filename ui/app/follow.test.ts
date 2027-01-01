import { expect, test } from "vitest";
import { createFollower } from "./follow";

/** Moves that are answered one by one, by calling `answer`. */
function slowApp() {
  const moves: [number, boolean][] = [];
  const waiting: (() => void)[] = [];
  const follower = createFollower<number>((to, goesOn) => {
    moves.push([to, goesOn]);
    return new Promise<void>((done) => waiting.push(done));
  });
  const answer = async () => {
    waiting.shift()!();
    await new Promise((done) => setTimeout(done));
  };
  return { follower, moves, answer };
}

test("steps in between are skipped while the app is still moving", async () => {
  const { follower, moves, answer } = slowApp();
  [1, 2, 3].forEach(follower.follow);
  expect(moves).toEqual([[1, true]]);
  await answer();
  expect(moves).toEqual([
    [1, true],
    [3, true],
  ]);
  await answer();
  follower.follow(4);
  expect(moves.at(-1)).toEqual([4, true]);
});

test("the last move comes after the step before it, and nothing after that", async () => {
  const { follower, moves, answer } = slowApp();
  [1, 2].forEach(follower.follow);
  const landed = follower.land(3);
  expect(moves).toEqual([[1, true]]);
  await answer();
  await answer();
  await landed;
  expect(moves).toEqual([
    [1, true],
    [3, false],
  ]);
});

test("a step that fails stops neither the drag nor its end", async () => {
  const moves: number[] = [];
  const follower = createFollower<number>(async (to, goesOn) => {
    moves.push(to);
    if (goesOn) throw new Error("refused");
  });
  follower.follow(1);
  await follower.land(2);
  expect(moves).toEqual([1, 2]);
});
