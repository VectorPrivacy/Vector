// The browser's menu only for text: over a game it offers Reload. The page still gets the click.
addEventListener('contextmenu', e => {
  const at = e.composedPath()[0];
  if (at.isContentEditable) return;
  if (at.matches?.('textarea, input:not([type=button], [type=submit], [type=reset], [type=checkbox], [type=radio], [type=range], [type=color], [type=file], [type=image])')) return;
  const picked = getSelection();
  for (let i = 0; i < (picked?.isCollapsed === false ? picked.rangeCount : 0); i++) {
    for (const r of picked.getRangeAt(i).getClientRects()) {
      if (e.clientX >= r.left && e.clientX <= r.right && e.clientY >= r.top && e.clientY <= r.bottom) return;
    }
  }
  e.preventDefault();
}, true);
