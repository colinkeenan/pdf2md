[← Fall 2016 Final Exam](43-fall-2016-final-exam.md) · [Contents](00-contents.md) · [Fall 2017 Final Exam →](45-fall-2017-final-exam.md)

---

# Fall 2017 Midterm Exam

<a id="00-front-matter"></a>


## <a id="s-8-321-quantum-theory-i-fall-2017"></a>8.321 Quantum Theory-I Fall 2017

<a id="01-midterm-quiz"></a>

## Midterm Quiz

<a id="02-oct-18-2017"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="pdf-p1" href="pdf/MIT8_321F17_Midterm_2017.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[PDF p. 1]</sup></a>

## Oct 18, 2017

<a id="useful-facts"></a>**Useful facts**.

<a id="eq-1"></a>

```math
\int due^{- au^{2}} = \sqrt{\frac{\pi}{a}} \qquad \text{(1)}
```

Ground state wave function of a 1d simple harmonic oscillator of mass $`m`$, frequency $`\omega`$ is

```math
\psi_0(x) = N_0 e^{-\frac{x^2}{2x_0^2}}
```

```math
x_{0} = \sqrt{\frac{\hbar}{m\omega}}
```

```math
N_0 = \frac{1}{\pi^{\frac{1}{4}}\sqrt{x_0}}
```

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">1. </span>**(25 points)**

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>We showed in class that Hermitian operators can always be diagonalized. Prove here that an anti-hermitian operator can always be diagonalized. What properties do its eigenvalues satisfy?

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>For any unitary operator $`U`$ show that the operators $`U + U^{\dagger}`$ and $`U - U^{\dagger}`$ commute with each other. Show that this implies that unitary operators can always be diagonalized.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(c) </span>What properties do the eigenvalues of a unitary operator satisfy?

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(d) </span>If $`O`$ is a Hermitian operator show that $`e^{iO}`$ is unitary.

```math
1
```

<div align="right"><a href="pdf/MIT8_321F17_Midterm_2017.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[PDF p. 1]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="pdf-p2" href="pdf/MIT8_321F17_Midterm_2017.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[PDF p. 2]</sup></a>

</div>

</div>

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">2. </span>**25 points**<br>
Consider a particle moving in one dimension with a potential $`V ( x )`$; the Hamiltonian is

<a id="eq-2"></a>

```math
H = \frac{p^{2}}{2 m} + V ( x ) \qquad \text{(2)}
```

Let $`| n \rangle`$ be the (normalized) energy eigenstates of $`H`$.

Now suppose the potential is changed suddenly at time $`t = 0`$ so that the new Hamiltonian is

<a id="eq-3"></a>

```math
H^{\prime} = \frac{p^{2}}{2 m} + V ( x - a ) \qquad \text{(3)}
```

Let $`| n^{\prime} \rangle`$ be the energy eigenstates of $`H^{\prime}`$.

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>Define an operator $`O_{a}`$ such that $`O_{a} | n \rangle = | n^{\prime} \rangle`$ for all $`n`$. On general grounds what can you say about $`O_{a}`$? Find an explicit expression for $`O_{a}`$ in terms of the momentum operator $`p`$.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>Suppose that for $`t< 0`$ the particle was in the ground state $`| 0 \rangle`$ of $`H`$. Assume that at $`t = 0^{+}`$ it stays in the same state. In terms of the operator $`O_{a}`$ and the states $`| n \rangle`$, what is the probability that at $`t = 0^{+}`$ it is in the ground state $`| 0^{\prime} \rangle`$ of $`H^{\prime}`$?

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(c) </span>Re-express your answer for the probability in the previous part as an integral over momentum and the momentum space wavefunction $`\langle p | 0 \rangle`$. Evaluate explicitly for the simple harmonic oscillator potential $`V ( x ) = \tfrac{1}{2} m\omega^{2} x^{2}`$.

</div>

</div>

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">3. </span>**(25 points)**<br>
A quantum particle with charge $`e`$ and mass $`m`$ moves in a time dependent electric field $`E = E ( t )`$ in one dimension. The function $`E ( t )`$ takes the values

<a id="eq-4"></a>

```math
E ( t ) = 0 \quad -\infty <t< 0 \qquad \text{(4)}
```

<a id="eq-5"></a>

```math
= E_{0} \quad 0 \leq t<t_{0} \qquad \text{(5)}
```

<a id="eq-6"></a>

```math
= 0 \quad t_{0} <t< \infty \qquad \text{(6)}
```

Assume that at $`t = -\infty`$ the particle is in a momentum eigenstate with $`p ( t = -\infty ) = p_{0}`$.

```math
2
```

<div align="right"><a href="pdf/MIT8_321F17_Midterm_2017.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[PDF p. 2]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="pdf-p3" href="pdf/MIT8_321F17_Midterm_2017.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[PDF p. 3]</sup></a>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>What is the expectation value $`\langle p \rangle`$ of the momentum at time $`t = + \infty`$? What is $`\langle ( \Delta p )^{2} \rangle`$ at $`t = \infty`$?

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>Find the change in the expectation value of the energy between $`t = \infty`$ and $`t = -\infty`$.

</div>

</div>

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">4. </span>**Ramsey interference (25 points)**<br>
A powerful protocol for manipulating a two level system is a set-up known as a Ramsey interferometer. Consider an atom with two internal states which we label $`| \downarrow \rangle`$ (the ground state g) and $`| \uparrow \rangle`$ (the excited state e). These two states have an energy splitting that we denote $`\hbar \omega_{0}`$. The atom is initially in the ground state. The atom is then subject to an oscillating external field that causes transitions between the two internal levels. A suitable Hamiltonian to describe this system is

<a id="eq-7"></a>

```math
H_{0} = \frac{\hbar \omega_{0}}{2} \sigma^{z} \qquad \text{(7)}
```

The atom is initially in the ground state. The atom is then subject to a time dependent external field that adds a term $`V ( t )`$ to the Hamiltonian of the form

<a id="eq-8"></a>

```math
V ( t ) = \tfrac{\hbar \Omega}{2} ( \cos ( \omega t ) \sigma^{x} + \sin ( \omega t ) \sigma^{y} ) \quad 0 <t<\tau \qquad \text{(8)}
```

<a id="eq-9"></a>

<!-- pdf2md:fix = 0 \quad \tau <t<T + \tau \qquad \text{(9)} -->

```math
= 0 \quad \tau <t<T + \tau \qquad \text{(9)}
```

<a id="eq-10"></a>

```math
= \tfrac{\hbar \Omega}{2} ( \cos ( \omega t ) \sigma^{x} + \sin ( \omega t ) \sigma^{y} ) \quad T + \tau <t<T + 2 \tau \qquad \text{(10)}
```

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>The time $`\tau`$ is chosen to correspond to what is known as a $`\frac{\pi}{2}`$ pulse. At the end of the first $`\frac{\pi}{2}`$ pulse suppose the atom is in the state $`\tfrac{1}{\sqrt{2}} ( | \downarrow \rangle + | \uparrow \rangle )`$. If the atom were instead prepared in the excited state $`e`$ at $`t = 0`$ what state will it be in after the first $`\frac{\pi}{2}`$ pulse?

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>Returning to the original situation where the atom is initially in the ground state, what state is it in at time $`T + \tau`$?

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(c) </span>Find the probability that at the end (_i.e_ at time $`t = T + 2 \tau`$), the atom is in the ground state $`g`$.

```math
3
```

</div>

</div>


---

[← Fall 2016 Final Exam](43-fall-2016-final-exam.md) · [Contents](00-contents.md) · [Fall 2017 Final Exam →](45-fall-2017-final-exam.md)
