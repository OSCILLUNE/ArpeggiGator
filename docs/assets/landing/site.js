(() => {
  const tabs = [...document.querySelectorAll('.engine-picker a')];
  const panels = tabs.map(tab => document.getElementById(tab.getAttribute('href').slice(1)));
  function select(index, focus = false) {
    tabs.forEach((tab, i) => {
      tab.setAttribute('aria-selected', String(i === index));
      tab.tabIndex = i === index ? 0 : -1;
      panels[i].hidden = i !== index;
    });
    if (focus) tabs[index].focus();
  }
  if (tabs.length && panels.every(Boolean)) {
    const list = tabs[0].parentElement;
    list.setAttribute('role', 'tablist');
    tabs.forEach((tab, i) => {
      tab.setAttribute('role', 'tab');
      tab.setAttribute('aria-controls', panels[i].id);
      panels[i].setAttribute('role', 'tabpanel');
      panels[i].setAttribute('aria-labelledby', tab.id);
      tab.addEventListener('click', event => { event.preventDefault(); select(i, true); });
      tab.addEventListener('keydown', event => {
        let next;
        if (event.key === 'ArrowRight' || event.key === 'ArrowDown') next = (i + 1) % tabs.length;
        else if (event.key === 'ArrowLeft' || event.key === 'ArrowUp') next = (i + tabs.length - 1) % tabs.length;
        else if (event.key === 'Home') next = 0;
        else if (event.key === 'End') next = tabs.length - 1;
        else return;
        event.preventDefault(); select(next, true);
      });
    });
    const direct = panels.findIndex(panel => '#' + panel.id === location.hash);
    select(direct >= 0 ? direct : 4);
  }
  document.querySelectorAll('.clip a').forEach(link => {
    const img = link.querySelector('img');
    const label = link.querySelector('.play-state');
    const poster = img.getAttribute('src');
    const name = link.dataset.name;
    let playing = false;
    link.setAttribute('role','button');
    link.setAttribute('aria-pressed','false');
    link.setAttribute('aria-label','Play ' + name);
    link.addEventListener('click', event => {
      if (event.ctrlKey || event.metaKey || event.shiftKey || event.altKey) return;
      event.preventDefault();
      playing = !playing;
      img.src = playing ? link.href : poster;
      label.textContent = playing ? 'Stop GIF' : 'Play GIF';
      link.setAttribute('aria-pressed', String(playing));
      link.setAttribute('aria-label', (playing ? 'Stop ' : 'Play ') + name);
    });
    link.addEventListener('keydown', event => {
      if (event.key === ' ') { event.preventDefault(); link.click(); }
    });
  });
})();
