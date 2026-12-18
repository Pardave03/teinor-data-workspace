/** @type {import('tailwindcss').Config} */
export default {
  darkMode: "class",
  content: ["./index.html", "./src/**/*.{js,ts,jsx,tsx}"],
  theme: {
    extend: {
      colors: {
        brand: {
          DEFAULT: "#1D6FDC",
          hover: "#1858B5",
          soft: "#E3EEFC",
        },
      },
    },
  },
  plugins: [],
};
