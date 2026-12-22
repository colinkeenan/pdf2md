[← Fall 2017 Midterm Exam](44-fall-2017-midterm-exam.md) · [Contents](00-contents.md)

---

# Fall 2017 Final Exam

<a id="00-front-matter"></a>


## <a id="s-8-321-quantum-theory-i-fall-2017"></a>8.321 Quantum Theory-I Fall 2017

<a id="01-final-exam"></a>

## Final Exam

<a id="02-dec-19-2017"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="pdf-p1" href="pdf/MIT8_321F17_Final_2017.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[PDF p. 1]</sup></a>

## Dec 19, 2017

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">1. </span>**(25 points)**<br>
A system of 3 qubits is prepared in the state

<a id="eq-1"></a>

```math
| \psi \rangle = \frac{1}{\sqrt{2}} ( | 0 0 0 \rangle + | 1 1 1 \rangle ) \qquad \text{(1)}
```

This is known as the Greenberger-Horne-Zeilinger (GHZ) state and has some interesting non-classical properties.

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>Calculate the reduced density matrix of the subsystem made up of the first and second qubit by tracing over the state of the third qubit. (Note: There are four orthogonal basis states in the Hilbert space of the qubits 1 and 2. Your answer should be in the form of an operator on this 2 qubit Hilbert space).

Does this density matrix describe a pure state of the two qubits?

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>The density matrix you calculated in the previous part has an eigenbasis in this Hilbert space. Describe the general eigenstates that have a non-zero eigenvalue. These are pure states of the two qubit subsystem. Are the two qubits necessarily entangled with each other in these states?

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(c) </span>Suppose we measure qubit 3 in the $`Z`$ basis and find 0. What is the state of the qubits 1 and 2 after the measurement? Are these two qubits entangled in this state?

</div>

</div>

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">2. </span>**(25 points)**<br>
Consider two spin-1 magnetic moments coupled together with the Hamiltonian

<a id="eq-2"></a>

```math
\begin{aligned} H &= J \vec{S}_{1} \cdot \vec{S}_{2} \\ & \quad 1 \end{aligned} \qquad \text{(2)}
```

<div align="right"><a href="pdf/MIT8_321F17_Final_2017.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[PDF p. 1]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="pdf-p2" href="pdf/MIT8_321F17_Final_2017.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[PDF p. 2]</sup></a>

with $`J> 0`$.

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>Show that $`\vec{S}_{tot} = \vec{S}_{1} + \vec{S}_{2}`$ commutes with the Hamiltonian. Explain why this should have been expected.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>The result of the previous part implies that the Hamiltonian can be diagonalized simultaneously with $`S_{tot}^{2} ,S_{tot}^{z}`$ . Use this to determine the spectrum and degeneracies of $`H`$. Do not attempt to determine the eigenstates. (Hint: Relate $`H`$ to $`S_{tot}^{2} ,S_{1}^{2} ,S_{2}^{2}`$). What are $`S_{tot}^{2} ,S_{tot}^{z}`$ for the ground state?

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(c) </span>Write the ground state wave function in the $`| m_{1} m_{2} \rangle`$ basis (_i.e_ the basis of eigenstates of $`S_{1}^{z} ,S_{2}^{z}`$) as

<a id="eq-3"></a>

```math
| \psi \rangle = \sum_{m_{1} ,m_{2}} a_{m_{1} ,m_{2}} | m_{1} ,m_{2} \rangle \qquad \text{(3)}
```

Use the known action of $`S_{tot}^{z}`$ on the ground state to constrain the coefficients $`a_{m_{1} ,m_{2}}`$.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(d) </span>Next use the known action of $`S_{tot}^{+}`$ on the ground state to completely determine the ground state wave function. Make sure that the wave function is normalized.

</div>

</div>

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">3. </span>**(25 points)**<br>
If the photon is hypothesized to have a small mass $`m_{\gamma}`$ then the usual Coulomb interaction potential will be modified. In the hydrogen atom the interaction of the electron with the proton will have the form

<a id="eq-4"></a>

```math
V ( r ) = - \frac{e^{2}}{r} e^{- \tfrac{rm\gamma}{\hbar c}} \qquad \text{(4)}
```

($`c`$ is the velocity of light). To leading non-vanishing order in $`m_{\gamma}`$ find the change in the energy eigenvalues for the hydrogen atom.

</div>

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">4. </span>**(25 points)**<br>
A spin-1$`/ 2`$ particle is confined to move in two dimensions and has the dispersion

<a id="eq-5"></a>

```math
H_{0} = \frac{( \vec{p} )^{2}}{2 m} - \lambda \vec{\sigma} \cdot \vec{p} \qquad \text{(5)}
```

Here $`\vec{p} = ( p_{x} ,p_{y} , 0 )`$ is the two dimensional momentum and $`\vec{\sigma}`$ are the usual Pauli matrices.

```math
2
```

<div align="right"><a href="pdf/MIT8_321F17_Final_2017.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[PDF p. 2]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="pdf-p3" href="pdf/MIT8_321F17_Final_2017.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[PDF p. 3]</sup></a>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>Find the energy eigenfunctions in the basis $`| \vec{p} , \pm \rangle`$ and their eigenvalues. Here $`\pm`$ refer to spin states with $`\sigma^{z} = \pm 1 .`$

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>Is $`H_{0}`$ invariant under (a) space translations? (b) two dimensional rotations? If so what are the Hermitian generators of these symmetries?

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(c) </span>The particle is subjected to a harmonic potential along the $`x`$ direction (with no potential in the $`y`$ direction).

<a id="eq-6"></a>

```math
V ( x ) = \frac{1}{2} m\omega^{2} x^{2} \qquad \text{(6)}
```

Which of the symmetries you found in the previous part survive in this potential?

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(d) </span>At $`\lambda = 0`$ obtain the eigenvalues of the full Hamiltonian $`H_{0} + V`$.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(e) </span>Consider the ground state when $`\lambda = 0`$. Calculate the shift of the energy of this state when $`\lambda \neq 0`$ but is small using perturbation theory upto second order.

<a id="hint"></a>Hint: Notice that $`p_{y}`$ is a constant of motion and so can be fixed. The motion in the $`x`$-direction is described by a perturbed 1$`d`$ harmonic oscillator. You will find it useful to use the representation of momentum in terms of the ladder operators of the oscillator.

```math
3
```

</div>

</div>


---

[← Fall 2017 Midterm Exam](44-fall-2017-midterm-exam.md) · [Contents](00-contents.md)
