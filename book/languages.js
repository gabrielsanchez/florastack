// The book's language menu, in the menu bar: the page you are on in each language the user guide is translated
// into. The English book is at the site's root and each translation in a folder named by its tag (book/i18n/<tag>/,
// built into target/book/<tag>/); a page not translated, such as the developer guide's, is the English one in every
// language's book. A test in xtask/src/book/translations.rs checks that this lists every folder of book/i18n/.
(() => {
    const languages = [
        ["en", "English"],
        ["es", "Español"],
        ["pt-BR", "Português (Brasil)"],
        ["fr", "Français"],
        ["de", "Deutsch"],
        ["ja", "日本語"],
    ];
    const bar = document.querySelector("#mdbook-menu-bar .right-buttons");
    // The 404 page's path_to_root is the site's address, not a relative path.
    if (!bar || typeof path_to_root !== "string" || path_to_root.includes(":") || path_to_root.startsWith("/")) {
        return;
    }
    const here = languages.some(([tag]) => tag === document.documentElement.lang) ? document.documentElement.lang : "en";
    const depth = (path_to_root.match(/\.\.\//g) || []).length;
    const parts = window.location.pathname.split("/");
    let page = parts.slice(parts.length - 1 - depth).join("/");
    if (page === "" || page.endsWith("/")) {
        page += "index.html";
    }
    const root = path_to_root + (here === "en" ? "" : "../");

    const menu = document.createElement("select");
    menu.className = "language-menu";
    menu.title = "Language";
    menu.setAttribute("aria-label", "Language");
    menu.style.cssText = "margin: 0 0.6rem; font: inherit; font-size: 1.4rem; color: var(--icons); background: var(--bg); border: none; cursor: pointer;";
    for (const [tag, name] of languages) {
        const option = document.createElement("option");
        option.value = root + (tag === "en" ? "" : tag + "/") + page;
        option.textContent = name;
        option.lang = tag;
        option.selected = tag === here;
        menu.append(option);
    }
    menu.addEventListener("change", () => {
        window.location.href = menu.value + window.location.hash;
    });
    bar.prepend(menu);
})();
