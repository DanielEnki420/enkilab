export type Language = 'de' | 'en';
type Project = { id: string; name: string; de: string; en: string; repo?: string };
export const projects: Project[] = [
  { id: 'ai-world-championship', name: 'AI World Championship', de: 'Ein monatlicher Vergleich von KI-Modellen mit nachvollziehbaren Quellen für die Wertungen.', en: 'A monthly comparison of AI models with traceable sources for the scores.' },
  { id: 'dwc', name: 'DWC Grower Edition', repo: 'dwc-grower-edition', de: 'Nährstoffrechner und Kulturtagebuch für Deep Water Culture, auch offline nutzbar.', en: 'An offline nutrient calculator and grow diary for deep water culture.' },
  { id: 'soil-coco', name: 'Soil & Coco Grower Edition', repo: 'soil-coco-grower-edition', de: 'Düngepläne, pH- und EC-Verlauf für den Anbau in Erde und Kokos.', en: 'Feeding schedules and pH and EC tracking for soil and coco cultivation.' },
  { id: 'ferrum-nova', name: 'Ferrum Nova', repo: 'ferrum-nova', de: 'Ein Echtzeitstrategiespiel für den Browser, entwickelt mit Rust und Bevy.', en: 'A browser-based real-time strategy game built with Rust and Bevy.' },
  { id: 'correctness-checks', name: 'Correctness Checks', repo: 'correctness-checks', de: 'Monitoring-Vorlagen prüfen, ob ein Dienst seine eigentliche Aufgabe erfüllt.', en: 'Monitoring templates check whether a service still performs its intended task.' },
  { id: 'humanism', name: 'Humanismus', repo: 'humanism', de: 'Eine mehrsprachige Einführung in säkularen Humanismus, Wissenschaft und Ethik.', en: 'A multilingual introduction to secular humanism, science and ethics.' },
  { id: 'atmotube', name: 'Atmotube Prometheus', repo: 'atmotube-prometheus', de: 'Luftmesswerte des Atmotube PRO über Bluetooth für Prometheus erfassen.', en: 'Collect Atmotube PRO air quality measurements over Bluetooth for Prometheus.' },
  { id: 'notes', name: 'Apple Notes to Pages', repo: 'apple-notes-to-pages', de: 'Apple-Notizen mit Bildern und Inhaltsverzeichnis in einem Pages-Dokument zusammenführen.', en: 'Collect Apple Notes in one Pages document with images and a table of contents.' }
];
