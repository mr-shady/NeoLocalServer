const pills = document.querySelectorAll('[data-theme-pick]');
const root = document.documentElement;

pills.forEach((btn) => {
  btn.addEventListener('click', () => {
    const theme = btn.getAttribute('data-theme-pick');
    root.setAttribute('data-theme', theme);
    pills.forEach((p) => p.classList.remove('active'));
    btn.classList.add('active');
  });
});
