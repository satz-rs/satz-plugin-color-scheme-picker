;(function initializePicker() {
  const root = document.documentElement
  const schemes = getComputedStyle(root).getPropertyValue('--satz-schemes').trim()
  // Deferred scripts can run before the theme stylesheet is applied.
  if (!schemes && document.readyState !== 'complete') {
    window.addEventListener('load', initializePicker, { once: true })
    return
  }
  if (schemes !== 'light dark') return
  const key = 'satz-color-mode'
  const controls = document.querySelectorAll('[data-satz-picker] select')
  function apply(value) {
    if (value === 'light' || value === 'dark') root.dataset.satzScheme = value
    else delete root.dataset.satzScheme
    for (const control of controls) control.value = root.dataset.satzScheme || 'system'
  }
  try {
    apply(localStorage.getItem(key))
  } catch {
    // A blocked storage API still permits a page-local choice.
    apply('system')
  }
  for (const control of controls) {
    control.closest('label').hidden = false
    control.addEventListener('change', () => {
      apply(control.value)
      try {
        if (control.value === 'system') localStorage.removeItem(key)
        else localStorage.setItem(key, control.value)
      } catch {
        // Keep the active palette until navigation.
      }
    })
  }
})()
