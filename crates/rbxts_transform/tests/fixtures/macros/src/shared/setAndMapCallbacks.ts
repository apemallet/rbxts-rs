declare const names: Set<string>;
declare const counts: Map<string, number>;
declare const others: Map<string, number>;

names.forEach(name => print(name));
names.forEach(() => print("one"));
names.forEach((name, again) => print(name, again));
names.forEach(name => {
	if (name === "a") return;
	print(name);
});
counts.forEach(count => print(count));
counts.forEach((count, name) => print(name, count));
counts.forEach((count, name) => others.set(name, count));
counts.forEach((_, name) => names.add(name));
counts.forEach((count, name, all) => print(name, count, all));
