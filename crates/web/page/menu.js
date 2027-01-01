/* On a phone the line above the panel has no room for all of it. What it leaves out is in a sheet below it.
   The sheet is filled from the line, so the line stays the one place that knows the links */
{
const bar = document.querySelector('.bar'), openers = [...document.querySelectorAll('[popovertarget=menu]')]
const sheet = Object.assign(document.createElement('nav'), { id: 'menu', popover: 'auto' })
sheet.setAttribute('aria-label', 'Menu')
const box = sheet.appendChild(document.createElement('div'))
document.body.append(sheet)
const open = () => sheet.matches(':popover-open')
const part = text => Object.assign(document.createElement('span'), { textContent: text })
/* What is in the line but not shown: links, and buttons that ask for it with data-menu */
const left = () => [...bar.querySelectorAll('a, button[data-menu], [data-menu] button')].filter(e => !e.closest('[hidden]') && !e.offsetParent)
/* A link stays a link. A button presses the one it stands for */
const copy = from => {
  const to = document.createElement(from.href ? 'a' : 'button')
  if (from.href) to.href = from.getAttribute('href')
  else to.onclick = () => from.click()
  // A number comes with its title, an icon with its name
  if (from.title) to.append(part(from.textContent), part(from.title))
  else {
    for (const n of from.childNodes) to.append(n.cloneNode(true))
    for (const e of to.querySelectorAll('[id]')) e.removeAttribute('id')
    if (!to.textContent.trim()) to.append(part(from.getAttribute('aria-label') ?? ''))
  }
  to.className = from.className
  if (from.hasAttribute('aria-current')) to.setAttribute('aria-current', from.getAttribute('aria-current'))
  return to
}
const fill = opener => {
  const all = left(), steps = all.filter(e => e.closest('ol')), rest = all.filter(e => !steps.includes(e))
  // What the page does, then where it leads, and last the number of the release
  const rank = e => e.id == 'version' ? 2 : +!!e.href
  rest.sort((a, b) => rank(a) - rank(b))
  const list = document.createElement('ol')
  list.append(...steps.map(s => { const li = document.createElement('li'); li.append(copy(s)); return li }))
  const links = rest.map(copy)
  // Whoever asked for the chapters gets them first
  box.replaceChildren(...!steps.length ? links : opener.dataset.first ? [list, ...links] : [...links, list])
  sheet.style.setProperty('--top', bar.getBoundingClientRect().bottom + 'px')
  for (const b of openers) b.classList.toggle('on', b == opener)
}
for (const b of openers) b.addEventListener('click', () => { if (!open()) fill(b) })
/* A choice closes it, and so does a tap on the dimmed page below the list */
sheet.addEventListener('click', e => { if (e.target == sheet || e.target.closest('a, button')) sheet.hidePopover() })
/* Closed, the keys are for the program again, unless the tap that closed it went somewhere else */
sheet.addEventListener('toggle', e => {
  if (e.newState != 'closed') return
  for (const b of openers) b.classList.remove('on')
  const at = document.activeElement
  if (at && at != document.body && !at.closest('#menu, [popovertarget]')) return
  const screen = document.getElementById('screen')
  screen?.focus({ preventScroll: true })
  // Before the tutorial starts there is no panel. The keys of the page work from anywhere but a button
  if (document.activeElement != screen) at?.blur()
})
/* While it is open, they are for the sheet: Escape closes it, and no knob turns behind it */
document.addEventListener('keydown', e => { if (open()) e.stopPropagation() }, true)
/* A phone turned sideways has the links in the line again */
addEventListener('resize', () => { if (open() && !openers.some(b => b.offsetParent)) sheet.hidePopover() })
}
