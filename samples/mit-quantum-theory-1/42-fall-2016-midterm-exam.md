[← Problem Set 12](41-problem-set-12.md) · [Contents](00-contents.md) · [Fall 2016 Final Exam →](43-fall-2016-final-exam.md)

---

# Fall 2016 Midterm Exam

<a id="00-front-matter"></a>


## <a id="s-8-321-quantum-theory-i-fall-2016"></a>8.321 Quantum Theory-I Fall 2016

<a id="01-midterm-quiz"></a>

## Midterm quiz

<a id="02-19-oct-2016"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="pdf-p1" href="pdf/MIT8_321F17_Midterm_2016.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[PDF p. 1]</sup></a>

## 19 Oct 2016

<a id="useful-facts"></a>**Useful facts**.

<a id="eq-1"></a>

```math
\int du e^{-au^2 + ibu} = \sqrt{\frac{\pi}{a}} e^{-\frac{b^2}{4a}} \qquad \text{(1)}
```

Ground state wave function of a 3d simple harmonic oscillator of mass $`m`$, frequency $`\omega`$ is

```math
\psi_0(\vec{r}) = N_0 e^{-\frac{r^2}{2x_0^2}}
```

```math
x_{0} = \sqrt{\frac{\hbar}{m\omega}}
```

```math
N_0 = \frac{1}{\pi^{\frac{3}{4}} x_0^{\frac{3}{2}}}
```

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">1. </span>**(20 points)**<br>
Consider a two level system with states $`| 0 \rangle`$ and $`| 1 \rangle`$. The Hamiltonian is known to be

<a id="eq-2"></a>

```math
H = a | 0 \rangle \langle 1 | + b | 1 \rangle \langle 0 | \qquad \text{(2)}
```

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>Write the condition on $`a,b`$ for this to be a legal Hamiltonian.

Assume this condition is satisfied for the rest of the problem.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>What are the eigenvalues of $`H`$?

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(c) </span>The system is prepared in the state $`| 0 \rangle`$ at $`t = 0`$. What is the probability that it will be found in state $`| 1 \rangle`$ after a time $`t`$?

```math
1
```

<div align="right"><a href="pdf/MIT8_321F17_Midterm_2016.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[PDF p. 1]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="pdf-p2" href="pdf/MIT8_321F17_Midterm_2016.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[PDF p. 2]</sup></a>

</div>

</div>

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">2. </span>**(20 points)**<br>
A spin-1$`/ 2`$ particle moves in three dimensions. A convenient basis for the Hilbert space are the states $`| p, \vec{S}_{z} = + \tfrac{\hbar}{2} \rangle , | \vec{p} ,S_{z} = - \tfrac{\hbar}{2} \rangle`$ where $`\vec{p}`$ is the momentum, and $`S^{z}`$ is the $`z`$-component of the spin. Suppose that the Hamiltonian is known to be

<a id="eq-3"></a>

```math
H = \frac{p^{2}}{2 m} - v \vec{\sigma} \cdot \vec{p} \qquad \text{(3)}
```

Here $`\vec{\sigma}`$ are the usual Pauli matrices that act on the spin degrees of freedom. ($`m`$ is a mass and $`v`$ a positive constant with dimensions of velocity. )

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>Is $`H`$ diagonal in the basis described above?

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>Find the energy eigenvalues.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(c) </span>Find the corresponding energy eigenfunctions.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(d) </span>Find the ground state energy. Is the ground state unique?

</div>

</div>

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">3. </span>**(30 points)**<br>
Consider a system with a total of $`k`$ possible states with a basis labellled $`| n \rangle . n = 1 ,\dots ..,k`$. In the expressions below we define $`| k + 1 \rangle \equiv | 1 \rangle`$. Consider two operators $`R_{1}`$ and $`R_{2}`$ defined in this space with the following properties:

<a id="eq-4"></a>

```math
R_{1} | n \rangle = | n + 1 \rangle \qquad \text{(4)}
```

<a id="eq-5"></a>

```math
R_{2} | n \rangle = e^{\tfrac{2 \pi in}{k}} | n \rangle \qquad \text{(5)}
```

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>Is either of $`R_{1}`$ or $`R_{2}`$ hermitian? Are either of them unitary?

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>$`R_{2}`$ is diagonal in the $`| n \rangle`$ basis, and has eigenvalues $`e \tfrac{2 \pi in}{k}`$. Find the eigenvalues of $`R_{1}`$.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(c) </span>Show that $`R_{1 , 2}`$ satisfy

<a id="eq-6"></a>

```math
R_{1} R_{2} = e^{- \tfrac{2 \pi i}{k}} R_{2} R_{1} \qquad \text{(6)}
```

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(d) </span>Suppose there is a Hermitian operator $`A`$ in this system that commutes with both $`R_{1}`$ and $`R_{2}`$. What can you say about $`A`$?

```math
2
```

<div align="right"><a href="pdf/MIT8_321F17_Midterm_2016.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[PDF p. 2]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="pdf-p3" href="pdf/MIT8_321F17_Midterm_2016.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[PDF p. 3]</sup></a>

</div>

</div>

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">4. </span>**(30 points)**<br>
A particle of mass $`m`$ is initially in the ground state of a three dimensional harmonic trap described by the potential $`V ( \vec{r} ) = \tfrac{1}{2} m\omega^{2} r^{2}`$. At time $`t = 0`$, the trap is suddenly released. The subsequent motion is determined by the free Hamiltonian. The questions below all refer to times $`t> 0`$.

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>What are $`\langle \vec{r} \rangle , \langle r^{2} \rangle , \langle \vec{p} \rangle , \langle p^{2} \rangle`$ as functions of $`t`$?

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>Write down the momentum space wavefunction $`\phi ( p, \vec{t} )`$ ? What is the probability distribution $`\mathcal{P} ( p, \vec{t} )`$ of the momentum $`\vec{p}`$ ?

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(c) </span>What is the position space wavefunction $`\psi ( \vec{r} ,t )`$? What is the probability $`P ( \vec{r} ,t )`$ of the position $`\vec{r}`$?

```math
3
```

</div>

</div>


---

[← Problem Set 12](41-problem-set-12.md) · [Contents](00-contents.md) · [Fall 2016 Final Exam →](43-fall-2016-final-exam.md)
