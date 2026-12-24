const icon=(body,extra='')=>'<svg class="icon" viewBox="0 0 24 24" aria-hidden="true" '+extra+'>'+body+'</svg>';
const line=d=>icon('<path d="'+d+'"/>');
export const ICONS={
  undo:line('M9 14 4 9l5-5M4 9h10a6 6 0 0 1 0 12h-3'),
  redo:line('m15 14 5-5-5-5M20 9H10a6 6 0 0 0 0 12h3'),
  reset:line('M4 5v5h5M4.6 10A8 8 0 1 1 4 14'),
  hint:line('M9.5 18h5M10.5 21h3M12 3a6 6 0 0 0-3.6 10.8c.7.6 1.1 1.3 1.1 2.2h5c0-.9.4-1.6 1.1-2.2A6 6 0 0 0 12 3Z'),
  byColor:icon('<rect x="4" y="5" width="4.4" height="14" rx="1"/><rect x="9.8" y="5" width="4.4" height="14" rx="1" fill="currentColor"/><rect x="15.6" y="5" width="4.4" height="14" rx="1"/>'),
  soundOn:line('M4 10v4h4l5 4V6l-5 4H4ZM16.5 9a4 4 0 0 1 0 6M19 6.5a8 8 0 0 1 0 11'),
  soundOff:line('M4 10v4h4l5 4V6l-5 4H4ZM17 10l4 4M21 10l-4 4'),
  help:icon('<circle cx="12" cy="12" r="9"/><path d="M9.6 9.3a2.5 2.5 0 1 1 3.5 2.6c-.8.4-1.1.9-1.1 1.8M12 16.8v.2"/>'),
  plus:line('M12 5v14M5 12h14'),
  check:line('m5 12.5 4.5 4.5L19 7.5'),
  close:line('M6 6l12 12M18 6 6 18'),
  play:icon('<path d="M8 5.5v13l10.5-6.5L8 5.5Z" fill="currentColor"/>'),
  pause:icon('<path d="M8 6v12M16 6v12" stroke-width="3.4"/>'),
  prev:line('M15 6l-6 6 6 6'),
  next:line('m9 6 6 6-6 6'),
  first:line('M18 6l-6 6 6 6M7 6v12'),
  shuffle:line('M4 7h3c5 0 5 10 10 10h3M17 14l3 3-3 3M4 17h3c1.700 0 2.800-1.100 3.700-2.600M13.300 9.600C14.200 8.100 15.300 7 17 7h3M17 4l3 3-3 3'),
  eye:icon('<path d="M2.500 12S6 5.500 12 5.500 21.500 12 21.500 12 18 18.500 12 18.500 2.500 12 2.500 12Z"/><circle cx="12" cy="12" r="2.800"/>'),
  robot:icon('<rect x="4.500" y="8" width="15" height="11" rx="2"/><path d="M12 8V4.500M9 13v1M15 13v1M2.500 12v3M21.500 12v3"/>'),
  people:icon('<circle cx="8.500" cy="8" r="3"/><circle cx="16.500" cy="9" r="2.400"/><path d="M3 19c0-3.300 2.400-5.500 5.500-5.500S14 15.700 14 19M15.500 14c3 0 5 1.900 5 5"/>'),
  watch:icon('<rect x="3.500" y="5" width="17" height="12" rx="1.500"/><path d="M8 20.500h8M10.500 8.800v4.400L14 11l-3.500-2.200Z"/>'),
  chart:line('M5 19V10M12 19V5M19 19v-6'),
  arrow:line('M5 12h14M13 6l6 6-6 6'),
  back:line('M12 4v11M7 10.500l5 5 5-5M5 20h14')
};
