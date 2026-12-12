// Add your real links here. Empty ones stay hidden.
const CONTACT_EMAIL = "";
const SOURCE_URL = "";

const menu = document.getElementById("menu");
const nav = document.getElementById("nav");
const setMenu = open => { nav.classList.toggle("open", open); menu.setAttribute("aria-expanded", open); };
menu.onclick = () => setMenu(!nav.classList.contains("open"));
nav.onclick = e => { if (e.target.tagName === "A") setMenu(false); };

const tree = {
  System: ["Apps", "Settings", "Cache", "Logs"],
  Home: ["Desktop", "Documents", "Downloads", "Pictures", "Music", "Videos", "Projects"],
  Applications: ["Installed", "Data"],
  Backups: [],
  Android: ["Shared"]
};
const roots = document.getElementById("roots");
const list = document.getElementById("folders");
function show(name) {
  for (const b of roots.children) b.setAttribute("aria-pressed", b.textContent === name);
  const paths = tree[name].length ? tree[name].map(f => `/${name}/${f}`) : [`/${name}`];
  list.replaceChildren(...paths.map(p => Object.assign(document.createElement("li"), { textContent: p })));
}
for (const name of Object.keys(tree)) {
  const b = Object.assign(document.createElement("button"), { type: "button", textContent: name });
  b.onclick = () => show(name);
  roots.append(b);
}
show("Home");

const links = document.getElementById("links");
[["Email the developer", CONTACT_EMAIL && `mailto:${CONTACT_EMAIL}`], ["View the source code", SOURCE_URL]]
  .filter(([, href]) => href)
  .forEach(([textContent, href]) => links.append(Object.assign(document.createElement("a"), { textContent, href })));
document.getElementById("year").textContent = new Date().getFullYear();
