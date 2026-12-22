[← Recitation 2 Notes](27-recitation-2-notes.md) · [Contents](00-contents.md) · [Recitation 5 Notes →](29-recitation-5-notes.md)

---

# Recitation 3 Notes

<a id="00-front-matter"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p12" href="pdf/MIT8_321F17_Rec3.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 12]</sup></a> <sup>Lecture 3 8.321 Quantum Theory I, Fall 2017</sup>


## <a id="s-recitation-3-oct-6-2017"></a>Recitation 3 (Oct. 6, 2017)

## <a id="s-3-1-neutrino-oscillations"></a>3.1 Neutrino Oscillations

This discussion follows Sakurai.

As another example of the dynamics of a two-state quantum mechanical system, we will now discuss neutrino oscillation. Neutrinos are fundamental particles that have no electric charge and very small mass. They interact only through the weak and gravitational forces. In nature, we have observed three flavors of neutrinos, denoted $`\nu_{e} , \nu_{\mu}`$, and $`\nu_{\tau}`$, but for simplicity, we will only consider $`\nu_{e}`$ and $`\nu_{\mu}`$.

The states $`| \nu_{e} \rangle`$ and $`| \nu_{\mu} \rangle`$ are referred to as _flavor eigenstates_, because they are eigenstates of the weak force Hamiltonian. In other words, the action of the weak force is diagonal on the flavor eigenstates: the electron neutrino $`\nu_{e}`$ couples only to the electron via the weak force, and the muon neutrino $`\nu_{\mu}`$ couples only to the muon via the weak force.

However, these flavor eigenstates are not eigenstates of the Hamiltonian $`H_{0}`$ describing a free neutrino. When a neutrino propagates freely (without undergoing interactions), its time evolution is dictated by the free Hamiltonian. We denote the eigenstates of $`H_{0}`$, known as _mass eigenstates_, by $`| \nu_{1} \rangle`$ and $`| \nu_{2} \rangle`$, with corresponding energy eigenvalues $`E_{1}`$ and $`E_{2}`$, respectively. These are states of well-defined mass.

We can decompose the flavor eigenstates in the mass eigenstate basis as

<a id="eq-3.1"></a>

```math
\begin{aligned} | \nu_{e} \rangle &= \cos \theta | \nu_{1} \rangle - \sin \theta | \nu_{2} \rangle , \\ | \nu_{\mu} \rangle &= \sin \theta | \nu_{1} \rangle + \cos \theta | \nu_{2} \rangle , \end{aligned} \qquad \text{(3.1)}
```

for some mixing angle $`\theta`$ that is determined experimentally. For this problem, let us assume that $`| \nu_{e} \rangle , | \nu_{\mu} \rangle , | \nu_{1} \rangle`$, and $`| \nu_{2} \rangle`$ are all momentum eigenstates of fixed momentum $`p`$. Because neutrinos propagate in the mass eigenstate basis, the flavor eigenstates oscillate into one another. That is, time evolution is dictated by the free Hamiltonian $`H_{0}`$, so if an electron neutrino propagates for a time $`t`$, its two mass eigenstate components will evolve with different frequencies and thus pick up a relative phase.

We now wish to calculate the probability that an electron neutrino propagates for a time $`t`$ and is found to still be an electron neutrino. We compute

<a id="eq-3.2"></a>

```math
\begin{aligned}
\langle \nu_e | U(t,0) | \nu_e \rangle &= (\cos \theta \langle \nu_1 | - \cos \theta \langle \nu_2 |) e^{-iH_0 t/\hbar} (\cos \theta | \nu_1 \rangle - \cos \theta | \nu_2 \rangle) \\ 
&= (\cos \theta \langle \nu_1 | - \cos \theta \langle \nu_2 |) \Big( \cos \theta e^{-iE_1 t/\hbar} | \nu_1 \rangle - \cos \theta e^{-iE_2 t/\hbar} | \nu_2 \rangle \Big) \\ 
&= \cos^2 \theta e^{-iE_1 t/\hbar} + \sin^2 \theta e^{-iE_2 t/\hbar}.
\end{aligned} \qquad \text{(3.2)}
```

Thus, we have

<a id="eq-3.3"></a>

```math
\begin{aligned}
P(\nu_e \to \nu_e) &= |\langle \nu_e | U(t,0) | \nu_e \rangle|^2 \\ 
&= \sin^4 \theta + \cos^4 \theta + \sin^2 \theta \cos^2 \theta \left[ e^{i(E_1 - E_2)t/\hbar} + e^{-i(E_1 - E_2)t/\hbar} \right] \\ 
&= \sin^4 \theta + \cos^4 \theta + 2\sin^2 \theta \cos^2 \theta \cos(\Delta E t/\hbar) \\ 
&= 1 - \sin^2(2\theta) \sin^2 \left( \frac{\Delta E t}{2\hbar} \right),
\end{aligned} \qquad \text{(3.3)}
```

where $`\Delta E = E_{1} - E_{2}`$. Because neutrinos have very small mass, they are highly relativistic in most conditions. Thus, to a good approximation, the energy eigenvalue for a neutrino in a momentum<span class="page" style="float:left;width:100%;margin:0.4em 0 0.6em"><span style="display:block;text-align:right"><a href="pdf/MIT8_321F17_Rec3.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 12]</sup></a></span><span style="display:block;height:2px;background:currentColor;opacity:0.25"></span><a id="p13" href="pdf/MIT8_321F17_Rec3.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 13]</sup></a> <sup>Lecture 3 8.321 Quantum Theory I, Fall 2017</sup></span> eigenstate is

<a id="eq-3.4"></a>

```math
E_{i} = \sqrt{p^{2} c^{2} + m_{i}^{2} c^{4}} \approx pc \left( 1 + \frac{m_{i}^{2} c^{2}}{2 p^{2}} \right) , \qquad \text{(3.4)}
```

where $`m_{i}`$ is the mass of the mass eigenstate $`| \nu_{i} \rangle`$. This gives

<a id="eq-3.5"></a>

```math
\Delta E = E_{1} - E_{2} \approx \frac{\Delta m^{2} c^{3}}{2 p} , \qquad \text{(3.5)}
```

where $`\Delta m^{2} = m_{1}^{2} - m_{2}^{2}`$. Therefore,

<a id="eq-3.6"></a>

```math
P(\nu_e \to \nu_e) = 1 - \sin^2(2\theta)\sin^2\left(\frac{\Delta m^2 c^3 t}{4p\hbar}\right) = 1 - \sin^2(2\theta)\sin^2\left(\Delta m^2 c^4 \frac{L}{4E\hbar c}\right), \qquad \text{(3.6)}
```

where $`L = ct`$ is the distance travelled by the neutrino and $`E = pc`$ is the neutrino energy, in the relativistic limit. By conservation of probability, this requires that

<a id="eq-3.7"></a>

```math
P(\nu_e \to \nu_\mu) = \sin^2(2\theta) \sin^2\left(\Delta m^2 c^4 \frac{L}{4E\hbar c}\right),\, \qquad \text{(3.7)}
```

which we can verify by direct computation.


---

[← Recitation 2 Notes](27-recitation-2-notes.md) · [Contents](00-contents.md) · [Recitation 5 Notes →](29-recitation-5-notes.md)
