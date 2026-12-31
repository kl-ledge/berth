// The line of the calm widget in the top bar: it says its setting « mot ». The phases of bar.ps1 alone
// add it to the widget (Install-BarWidget).
export const bar = ({ settings }) => ({ parts: [{ text: `Calme ${settings.mot}` }] });
